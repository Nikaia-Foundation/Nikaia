// crates/nikaia-std/src/process.rs
//
// `std::process`: start another program and wait for what it says
// ([ADR-243](../../../docs/specification/adr/adr-243.md), on
// [ADR-rust-boundary-1](../../../docs/specification/adr/adr-rust-boundary-1.md) D14's decision that
// `std` gains a subprocess).
//
// **One call, run to the end.** `run` starts a program, hands it its
// arguments, waits for it to finish and hands back its exit code and its two
// output streams as text. That is the shape every caller this tree has wants -
// `cargo metadata` for `nikaia describe`, `rustc` for a compiler written in
// Nikaia - and it is the one that needs no handle a program has to close.
//
// **A non-zero exit is an answer, not a failure.** What fails is not being
// able to start the program, or output that is not text; how the program
// ended is `code` and `ok`, and the caller decides what a `1` means. A tool's
// refusal is information the tool printed, and a `catch` would lose it.
//
// **The wait gives the thread up** (D3). The child is waited for on a thread
// of its own and the calling task parks on the runtime's bell, so a program at
// `user-pool = 1` keeps serving its other tasks while a build runs.
//
// **What the run cost is that one program's** ([ADR-368](../../../docs/specification/adr/adr-368.md)
// D3). The clock is read just before the start and just after the wait; the
// wait is `wait4` on the child (crate `child-usage`, which holds the `unsafe`),
// after both pipes are read to their end - waiting first would leave a child
// that fills a pipe blocked for ever.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command as OsCommand, Stdio};
use std::time::{Duration, Instant};

use crate::io::IoError;

/// `process::is_operand(text)`: whether an argument is read as an operand,
/// not an option ([ADR-raw-sinks-1](../../../docs/specification/adr/adr-raw-sinks-1.md)
/// D18). Its Nikaia half, `runtime/raw_sinks.nika`, the entry in
/// `std.contracts`.
pub use crate::runtime::is_operand;

/// `process::is_shell(program)` and `process::is_runner(program)`: whether
/// a program runs its arguments as code, or starts a program named among
/// them ([ADR-raw-sinks-1](../../../docs/specification/adr/adr-raw-sinks-1.md)
/// D19), and `process::shells()` / `process::runners()`, the one list.
/// Their Nikaia half, `runtime/raw_sinks.nika`, the entries in
/// `std.contracts`.
pub use crate::runtime::{is_runner, is_shell, runner_operand, runner_options, runners, shells};

/// **A command as a value** ([ADR-process-command-v1](../../../docs/specification/adr/adr-process-command-v1.md)
/// D1-D3): `process::command(program, args)`, its links and its endings,
/// written in Nikaia, `runtime/process_command.nika`. Its endings start the
/// program through `run` and `spawn` below.
pub use crate::runtime::{Command, ProcessError, command};

/// **The endings of a [`Command`]** (ADR-process-command-v1 D3): each is its
/// Nikaia function in `runtime/process_command.nika`, handing back the bare
/// error as every `std` call does (`fs::size`'s pattern).
impl Command {
    /// Start it, wait for its end, and hand back what it said (D3).
    pub async fn run(&self) -> Result<Output, IoError> {
        crate::runtime::command_ran(self)
            .await
            .map_err(|thrown| thrown.split().0)
    }

    /// Its standard output where it exited with `0`, else `ProcessError` (D3).
    pub async fn text(&self) -> Result<crate::block::Text, ProcessError> {
        crate::runtime::command_text(self)
            .await
            .map_err(|thrown| thrown.split().0)
    }

    /// Start it and hand it back running (D3).
    pub fn spawn(&self) -> Result<Child, IoError> {
        crate::runtime::command_spawned(self).map_err(|thrown| thrown.split().0)
    }
}

/// What a program that ran to its end left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// The exit code, or `-1` where the program was ended by a signal and has
    /// none (D2).
    pub code: i64,
    /// Whether the program says it succeeded: an exit code of `0`.
    pub ok: bool,
    /// Everything it wrote to standard output.
    pub stdout: crate::block::Text,
    /// Everything it wrote to standard error.
    pub stderr: crate::block::Text,
    /// From just before it started to just after it was waited for, on the
    /// monotonic clock.
    pub elapsed: Duration,
    /// The processor time it and everything it waited for used in user mode.
    /// Zero where the platform is not Unix.
    pub user_time: Duration,
    /// The same in kernel mode. Zero where the platform is not Unix.
    pub system_time: Duration,
    /// The most memory it held resident, in KiB, as the operating system
    /// reports it for that one program; `None` where the platform is not Unix.
    /// On Linux never below the caller's own high-water mark before the start
    /// (ADR-368 D3).
    pub max_rss_kib: Option<i64>,
    /// Whether `within` ran out and the program was ended (ADR-243 D9).
    pub timed_out: bool,
}

/// **Where one of the child's output streams goes** (ADR-243 D10, D11): into
/// `Output` as text, to the caller's own stream as the child writes it, to
/// the null device, or to a file; in the last three `Output` holds `""` for
/// it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum Stream {
    /// Read through a pipe to its end and handed back in `Output`.
    #[default]
    Captured,
    /// The caller's own stream, shared with the child.
    Inherited,
    /// The null device: what the child writes there is gone (D11).
    Discarded,
    /// This file, created or truncated before the child starts (D11). A
    /// relative path is read from the caller's working directory, as every
    /// path the program opens, not from `dir`.
    File(crate::block::Text),
    /// This file, created where it is missing and written at its end (a
    /// shell's `>>`, ADR-process-command-v1 D2).
    Append(crate::block::Text),
    /// Read through a pipe as `Captured`, and each piece also written to this
    /// file, created or truncated before the child starts (D2).
    Tee(crate::block::Text),
    /// Where the child's standard output goes (a shell's `2>&1`, D2).
    IntoStdout,
    /// Where the child's standard error goes (a shell's `1>&2`, D2).
    IntoStderr,
}

/// **What the child reads on its standard input** (ADR-243 D10): nothing, the
/// caller's own standard input, the given text, written while the output
/// is read and then closed, or a file opened for reading before the start
/// (ADR-process-command-v1 D2).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum Input {
    /// An input that is at its end at once.
    #[default]
    Closed,
    /// The caller's own standard input, shared with the child.
    Inherited,
    /// This text, written on a thread of its own, then closed.
    Text(crate::block::Text),
    /// This file, opened for reading before the child starts (a shell's `<`).
    File(crate::block::Text),
}

/// **A stream this program reads to its end**: the reading end of the pipe
/// the child writes to, and the file a `Tee` writes each piece to as well.
struct Reading {
    pipe: std::io::PipeReader,
    tee: Option<std::fs::File>,
}

impl Reading {
    /// Everything the child wrote, each piece written to the `Tee`'s file
    /// as it comes.
    fn drained(mut self) -> std::io::Result<Vec<u8>> {
        let mut held = Vec::new();
        let mut piece = [0u8; 8192];
        loop {
            let n = match self.pipe.read(&mut piece) {
                Ok(0) => return Ok(held),
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            if let Some(file) = self.tee.as_mut() {
                file.write_all(&piece[..n])?;
            }
            held.extend_from_slice(&piece[..n]);
        }
    }
}

/// Where one output stream goes, opened: a pipe this program reads, the
/// caller's own stream, the null device or a file.
enum Sink {
    Read(std::io::PipeWriter, Reading),
    Inherited,
    Discarded,
    File(std::fs::File),
}

/// The file at `path` opened for writing, at its end where `append`, else
/// created or truncated; one that cannot be opened is the call's `IoError`,
/// naming the path (ADR-243 D11).
fn written(path: crate::block::Text, append: bool) -> Result<std::fs::File, IoError> {
    let path = String::from(path);
    let opened = if append {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
    } else {
        std::fs::File::create(&path)
    };
    opened.map_err(|e| IoError::of(e, &path))
}

/// A pipe for a stream this program reads, the `Tee`'s file beside it.
fn piped(tee: Option<std::fs::File>) -> Result<Sink, IoError> {
    let (pipe, writer) = std::io::pipe().map_err(|e| IoError::of(e, "a pipe"))?;
    Ok(Sink::Read(writer, Reading { pipe, tee }))
}

impl Stream {
    /// The stream opened, `None` for one that goes where the other goes.
    fn sink(self) -> Result<Option<Sink>, IoError> {
        Ok(Some(match self {
            Stream::Captured => piped(None)?,
            Stream::Tee(path) => piped(Some(written(path, false)?))?,
            Stream::Inherited => Sink::Inherited,
            Stream::Discarded => Sink::Discarded,
            Stream::File(path) => Sink::File(written(path, false)?),
            Stream::Append(path) => Sink::File(written(path, true)?),
            Stream::IntoStdout | Stream::IntoStderr => return Ok(None),
        }))
    }
}

impl Sink {
    /// The child's handle for the stream (`stdout` says which, for the
    /// caller's own), a second one where the other stream goes here too, and
    /// what this program reads of it.
    fn stdio(
        self,
        stdout: bool,
        twice: bool,
    ) -> Result<(Stdio, Option<Stdio>, Option<Reading>), IoError> {
        let cloned = |e| IoError::of(e, "a stream");
        Ok(match self {
            Sink::Read(writer, reading) => {
                let second = match twice {
                    true => Some(Stdio::from(writer.try_clone().map_err(cloned)?)),
                    false => None,
                };
                (Stdio::from(writer), second, Some(reading))
            }
            Sink::Inherited => {
                let own = || match stdout {
                    true => Stdio::from(std::io::stdout()),
                    false => Stdio::from(std::io::stderr()),
                };
                (Stdio::inherit(), twice.then(own), None)
            }
            Sink::Discarded => (Stdio::null(), twice.then(Stdio::null), None),
            Sink::File(file) => {
                let second = match twice {
                    true => Some(Stdio::from(file.try_clone().map_err(cloned)?)),
                    false => None,
                };
                (Stdio::from(file), second, None)
            }
        })
    }
}

/// **Both output streams opened** (ADR-243 D10, D11, ADR-process-command-v1
/// D2), each as its `Stream` says: one `IntoStdout` or `IntoStderr` shares
/// the other's handle. A stream into itself, or each into the other, starts
/// nothing (D2; `NK2730` refuses one written so).
fn outputs(stdout: Stream, stderr: Stream) -> Result<Outputs, IoError> {
    if stdout == Stream::IntoStdout || stderr == Stream::IntoStderr {
        return Err(IoError::Other(
            "a stream of a program is sent into itself".to_string(),
        ));
    }
    if stdout == Stream::IntoStderr && stderr == Stream::IntoStdout {
        return Err(IoError::Other(
            "each output stream of a program is sent into the other".to_string(),
        ));
    }
    let out = stdout.sink()?;
    let err = stderr.sink()?;
    Ok(match (out, err) {
        (Some(out), Some(err)) => {
            let (stdout, _, out) = out.stdio(true, false)?;
            let (stderr, _, err) = err.stdio(false, false)?;
            Outputs {
                stdout,
                stderr,
                out,
                err,
            }
        }
        (Some(out), None) => {
            let (stdout, stderr, out) = out.stdio(true, true)?;
            let stderr = stderr.unwrap_or_else(Stdio::null);
            Outputs {
                stdout,
                stderr,
                out,
                err: None,
            }
        }
        (None, Some(err)) => {
            let (stderr, stdout, err) = err.stdio(false, true)?;
            let stdout = stdout.unwrap_or_else(Stdio::null);
            Outputs {
                stdout,
                stderr,
                out: None,
                err,
            }
        }
        (None, None) => unreachable!("each stream into the other is refused above"),
    })
}

/// The child's two output handles, and what this program reads of each.
struct Outputs {
    stdout: Stdio,
    stderr: Stdio,
    out: Option<Reading>,
    err: Option<Reading>,
}

impl Input {
    /// The child's handle for its input; a `File` that cannot be opened is
    /// the call's `IoError`, naming the path.
    fn stdio(&self) -> Result<Stdio, IoError> {
        Ok(match self {
            Input::Closed => Stdio::null(),
            Input::Inherited => Stdio::inherit(),
            Input::Text(_) => Stdio::piped(),
            Input::File(path) => {
                let path = String::from(path.clone());
                Stdio::from(std::fs::File::open(&path).map_err(|e| IoError::of(e, &path))?)
            }
        })
    }
}

/// What the thread beside the task hands back: the two streams' bytes, and
/// how the program ended with what it used.
struct Ran {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    waited: child_usage::Waited,
    elapsed: Duration,
    timed_out: bool,
}

/// The streams a run was asked for (ADR-243 D10), the output ones opened.
struct Streams {
    stdin: Input,
    stdin_handle: Stdio,
    outputs: Outputs,
    /// Whether the child starts in a process group of its own
    /// (ADR-process-command-v1 D2's `group`).
    group: bool,
}

/// Start the program, read both pipes to their end - standard error on a
/// thread of its own, so that neither pipe fills while the other is read -
/// and only then wait for it. An input text is written on a third thread, so
/// a child that writes before it reads does not block on a full pipe; a child
/// that ends before it has read it all is no failure.
fn started(
    program: &Path,
    args: &[String],
    dir: &str,
    environment: Option<Vec<(OsString, OsString)>>,
    within: Option<Duration>,
    streams: Streams,
) -> std::io::Result<Ran> {
    let started = Instant::now();
    // Before a child starts (ADR-output-buffering-v1 D3.4).
    crate::io::out_point();
    let mut command = OsCommand::new(program);
    if let Some(environment) = environment {
        command.env_clear().envs(environment);
    }
    // The launcher's variables are this program's, not its child's
    // (ADR-program-path-1 D3).
    command
        .env_remove(crate::env::EXE_VAR)
        .env_remove(crate::env::MAIN_VAR)
        .env_remove(crate::env::SHOWN_VAR);
    #[cfg(unix)]
    if within.is_some() || streams.group {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let Outputs {
        stdout: out_handle,
        stderr: err_handle,
        out,
        err,
    } = streams.outputs;
    let mut child = command
        .args(args)
        .current_dir(dir)
        .stdin(streams.stdin_handle)
        .stdout(out_handle)
        .stderr(err_handle)
        .spawn()?;
    // The writing ends of the pipes this program reads are the child's
    // alone from here, so a read ends where the child's last copy closes.
    drop(command);
    let writer = match (streams.stdin, child.stdin.take()) {
        (Input::Text(text), Some(mut pipe)) => {
            Some(std::thread::spawn(move || -> std::io::Result<()> {
                match pipe.write_all(text.as_bytes()) {
                    Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
                    written => written,
                }
            }))
        }
        _ => None,
    };
    let expired = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let watchdog = within.map(|limit| {
        let (done, wake) = std::sync::mpsc::channel::<()>();
        let pid = child.id();
        let expired = expired.clone();
        let thread = std::thread::spawn(move || {
            if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = wake.recv_timeout(limit) {
                expired.store(true, std::sync::atomic::Ordering::SeqCst);
                child_usage::kill_group(pid);
            }
        });
        (done, thread)
    });
    let beside = std::thread::spawn(move || -> std::io::Result<Vec<u8>> {
        err.map_or(Ok(Vec::new()), Reading::drained)
    });
    let (stdout, read) = match out.map_or(Ok(Vec::new()), Reading::drained) {
        Ok(bytes) => (bytes, Ok(())),
        Err(e) => (Vec::new(), Err(e)),
    };
    let stderr = beside
        .join()
        .unwrap_or_else(|_| Err(std::io::Error::other("reading standard error panicked")));
    let written = writer.map_or(Ok(()), |thread| {
        thread
            .join()
            .unwrap_or_else(|_| Err(std::io::Error::other("writing standard input panicked")))
    });
    let waited = child_usage::wait(child)?;
    let elapsed = started.elapsed();
    if let Some((done, thread)) = watchdog {
        drop(done);
        let _ = thread.join();
    }
    read?;
    written?;
    Ok(Ran {
        stdout,
        stderr: stderr?,
        waited,
        elapsed,
        timed_out: expired.load(std::sync::atomic::Ordering::SeqCst),
    })
}

/// Start `program` with `args` in the directory `dir`, wait for it to finish,
/// and hand back what it said.
///
/// `program` is looked for on the caller's `PATH` where it has no path
/// separator in it, and started by the full name found (ADR-243 D6). The
/// child's environment is the caller's, changed by `env_clear`, then
/// `env_remove`, then `env` (D5); an entry no platform accepts starts nothing
/// and throws `IoError::Other` naming every one (D7). It fails with
/// `IoError::NotFound(program)` where nothing is there,
/// `IoError::PermissionDenied(program)` where it may not be run, and
/// `IoError::NotText` where either stream is not UTF-8.
///
/// `stdin` is what the child reads, `stdout` and `stderr` where its output
/// goes (D10); the defaults close its input and capture both streams.
#[allow(clippy::too_many_arguments)]
pub async fn run(
    program: &str,
    args: crate::block::List<crate::block::Text>,
    dir: &str,
    env: crate::block::List<(crate::block::Text, crate::block::Text)>,
    env_remove: crate::block::List<crate::block::Text>,
    env_clear: bool,
    within: Option<Duration>,
    stdin: Input,
    stdout: Stream,
    stderr: Stream,
) -> Result<Output, IoError> {
    command_run(
        program, args, dir, env, env_remove, env_clear, within, stdin, stdout, stderr, false,
    )
    .await
}

/// **`process::Command::run`'s platform call** (ADR-process-command-v1 D3,
/// ADR-platform-layer-v1): `run` with `group`, which starts the child in a
/// process group of its own (D2). `std`'s own.
#[allow(clippy::too_many_arguments)]
pub async fn command_run(
    program: &str,
    args: crate::block::List<crate::block::Text>,
    dir: &str,
    env: crate::block::List<(crate::block::Text, crate::block::Text)>,
    env_remove: crate::block::List<crate::block::Text>,
    env_clear: bool,
    within: Option<Duration>,
    stdin: Input,
    stdout: Stream,
    stderr: Stream,
    group: bool,
) -> Result<Output, IoError> {
    let args: Vec<String> = args.into_iter().map(String::from).collect();
    let named = program.to_string();
    let (found, environment) = prepared(program, env, env_remove, env_clear)?;
    let dir = dir.to_string();
    // The input text goes to the thread beside the task, so it crosses as
    // Rust's (D8): a block's text never leaves its task (D9).
    let stdin = match stdin {
        Input::Text(text) => Input::Text(crate::block::Text::from(String::from(text))),
        other => other,
    };
    let streams = Streams {
        stdin_handle: stdin.stdio()?,
        stdin,
        outputs: outputs(stdout, stderr)?,
        group,
    };
    let finished =
        crate::rt::io::beside(move || started(&found, &args, &dir, environment, within, streams))
            .await
            .map_err(|e| IoError::of(e, &named))?;
    // The bad line is a view of what the child wrote (ADR-not-text-v1 D1, D2).
    let not_text = |what: String, e: std::string::FromUtf8Error| {
        let at = e.utf8_error().valid_up_to();
        crate::io::BadText::in_whole(what, &crate::bytes::Bytes::from(e.into_bytes()), at)
    };
    let stdout = String::from_utf8(finished.stdout)
        .map_err(|e| not_text(format!("{named}'s standard output"), e))?;
    let stderr = String::from_utf8(finished.stderr)
        .map_err(|e| not_text(format!("{named}'s standard error"), e))?;
    let status = finished.waited.status;
    Ok(Output {
        code: status.code().map(i64::from).unwrap_or(-1),
        ok: status.success(),
        stdout: crate::block::Text::from(stdout),
        stderr: crate::block::Text::from(stderr),
        elapsed: finished.elapsed,
        user_time: finished.waited.user_time,
        system_time: finished.waited.system_time,
        max_rss_kib: finished.waited.max_rss_kib,
        timed_out: finished.timed_out,
    })
}

/// **The program found and the child's environment**, shared by `run` and
/// `spawn` (ADR-243 D5-D7, D11): every entry checked first (D7), then the
/// program looked for on the caller's `PATH` (D6), then the environment
/// merged (D5), `None` where the call changes nothing in it.
#[allow(clippy::type_complexity)]
fn prepared(
    program: &str,
    env: crate::block::List<(crate::block::Text, crate::block::Text)>,
    env_remove: crate::block::List<crate::block::Text>,
    env_clear: bool,
) -> Result<(PathBuf, Option<Vec<(OsString, OsString)>>), IoError> {
    // Toward the operating system's process the program's lists cross as
    // Rust's (D8): the same memory, outside every block.
    let invalid = invalid_entries(&env, &env_remove);
    if !invalid.is_empty() {
        return Err(IoError::Other(format!(
            "{program}: the environment has entries no platform accepts: {}",
            invalid.join("; ")
        )));
    }
    // Toward the operating system's process the program's lists cross as
    // Rust's (D8): the same memory, outside every block.
    let env: Vec<(String, String)> = env
        .into_iter()
        .map(|(name, value)| (String::from(name), String::from(value)))
        .collect();
    let env_remove: Vec<String> = env_remove.into_iter().map(String::from).collect();
    let found = found_on_path(
        program,
        std::env::var_os("PATH").as_deref(),
        std::env::var_os("PATHEXT").as_deref(),
        cfg!(windows),
    )
    .ok_or_else(|| IoError::NotFound(PathBuf::from(program)))?;
    let environment = (env_clear || !env_remove.is_empty() || !env.is_empty()).then(|| {
        merged(
            std::env::vars_os(),
            env_clear,
            &env_remove,
            &env,
            cfg!(windows),
        )
    });
    Ok((found, environment))
}

/// **Every environment entry no platform accepts** (ADR-243 D7): its
/// Nikaia half, `runtime/env.nika` (#2044).
pub use crate::runtime::invalid_entries;

/// **The child's environment** (ADR-243 D5): `inherited`, or nothing where
/// `clear`; without each name in `remove`; then each pair in `set`, in order,
/// a later pair replacing an earlier one of the same name. Which entries stay
/// is decided in Nikaia (`runtime/env.nika`'s `merged`, on the names' bytes,
/// `windows` saying how they compare); here the entries are only taken from
/// Rust's `OsString`s, which Nikaia has no type for (#2131).
pub fn merged(
    inherited: impl IntoIterator<Item = (OsString, OsString)>,
    clear: bool,
    remove: &[String],
    set: &[(String, String)],
    windows: bool,
) -> Vec<(OsString, OsString)> {
    let inherited: Vec<(OsString, OsString)> = if clear {
        Vec::new()
    } else {
        inherited.into_iter().collect()
    };
    let bytes = |name: &OsStr| crate::bytes::Bytes::from(name.as_encoded_bytes());
    let names: Vec<crate::bytes::Bytes> = inherited.iter().map(|(name, _)| bytes(name)).collect();
    let removed: Vec<crate::bytes::Bytes> =
        remove.iter().map(|name| bytes(OsStr::new(name))).collect();
    let named: Vec<crate::bytes::Bytes> = set
        .iter()
        .map(|(name, _)| bytes(OsStr::new(name)))
        .collect();
    crate::runtime::merged(&names, clear, &removed, &named, windows)
        .into_iter()
        .map(|at| match inherited.get(at as usize) {
            Some(entry) => entry.clone(),
            None => {
                let (name, value) = &set[at as usize - inherited.len()];
                (OsString::from(name), OsString::from(value))
            }
        })
        .collect()
}

/// **Where `program` is started from** (ADR-243 D6): itself where it holds a
/// path separator, otherwise the first file of that name on the caller's
/// `path` that may be run - with each `pathext` ending tried where `windows`
/// and the name has none. A directory on `path` that is relative, the empty
/// one among them, is the caller's working directory, so the name found does
/// not depend on the child's `dir`.
pub fn found_on_path(
    program: &str,
    path: Option<&OsStr>,
    pathext: Option<&OsStr>,
    windows: bool,
) -> Option<PathBuf> {
    let separated = program.contains('/') || (windows && program.contains('\\'));
    if separated {
        return Some(PathBuf::from(program));
    }
    if program.is_empty() {
        return None;
    }
    let endings: Vec<String> = if windows && Path::new(program).extension().is_none() {
        pathext
            .and_then(OsStr::to_str)
            .unwrap_or(".COM;.EXE;.BAT;.CMD")
            .split(';')
            .filter(|ending| !ending.is_empty())
            .map(str::to_string)
            .collect()
    } else {
        vec![String::new()]
    };
    let here = std::env::current_dir().ok();
    for directory in std::env::split_paths(path?) {
        let directory = match (directory.is_absolute(), &here) {
            (true, _) => directory,
            (false, Some(here)) => here.join(directory),
            (false, None) => directory,
        };
        for ending in &endings {
            let candidate = directory.join(format!("{program}{ending}"));
            if runnable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

/// **Where `process::run(program, ..)` would start `program` from**
/// (#3609): what [`found_on_path`] answers for this process's `PATH` and
/// `PATHEXT`, the lookup `run` and `spawn` make, so the two never disagree.
/// Null where there is none, a name with a path separator included: it is
/// answered only where that file may be run.
pub fn find_program(program: &str) -> Option<crate::fs::Path> {
    found_on_path(
        program,
        std::env::var_os("PATH").as_deref(),
        std::env::var_os("PATHEXT").as_deref(),
        cfg!(windows),
    )
    .filter(|found| runnable(found))
}

/// **This process's id** (#3609): a platform primitive
/// (ADR-platform-layer-v1 D2), one call.
pub fn id() -> i64 {
    i64::from(std::process::id())
}

/// **The id of the process that started this one** (#3609): a platform
/// primitive (ADR-platform-layer-v1 D2), one call. After that process ended,
/// it is the id of whichever process took this one over.
#[cfg(unix)]
pub fn parent_id() -> i64 {
    i64::from(std::os::unix::process::parent_id())
}

/// Off Unix the platform call is not written yet: 0, which no process
/// has as its id there (ADR-platform-layer-v1 D3).
#[cfg(not(unix))]
pub fn parent_id() -> i64 {
    0
}

/// Whether `candidate` is a file this process may start.
fn runnable(candidate: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(candidate) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

// **A program started and not yet waited for** (#1177): `spawn` starts it and
// hands back a `Child` at once, the shape of Rust's `Command::spawn`, for a
// caller that polls it (`try_wait`), gives up on it (`kill`) or says something
// while it runs. Its two output streams are read to their end on threads of
// their own from the start, so a child that writes much never blocks on a
// full pipe while nobody waits; `wait` hands them back as text read lossily
// (a byte that is not UTF-8 becomes U+FFFD), which is what a tool that only
// shows another program's output wants.

/// What `spawn` hands back: the child, the two threads reading its output,
/// and how it ended once that is known.
#[derive(Debug)]
pub struct Child {
    named: String,
    pid: i64,
    /// Whether it leads a process group of its own, which `kill` ends whole
    /// (ADR-process-command-v1 D3).
    group: bool,
    started: Instant,
    child: Option<std::process::Child>,
    stdout: Option<std::thread::JoinHandle<Vec<u8>>>,
    stderr: Option<std::thread::JoinHandle<Vec<u8>>>,
    status: Option<std::process::ExitStatus>,
}

/// The pipe read to its end on a thread of its own; what could not be read
/// is left out.
fn drained(pipe: Option<Reading>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || pipe.map_or(Vec::new(), |pipe| pipe.drained().unwrap_or_default()))
}

/// Start `program` with `args` and hand it back running. It takes `run`'s
/// options but `within`, with `run`'s rules (ADR-243 D5-D7, D10, D11): the
/// same call starts the same child. By default its standard input is closed
/// and its standard output and standard error are read on threads of their
/// own; a stream that is `Inherited`, `Discarded` or a `File` is not read,
/// and `wait` hands back `""` for it. It fails with
/// `IoError::NotFound(program)` where nothing is there,
/// `IoError::PermissionDenied(program)` where it may not be run, and with
/// the path where a `File` stream cannot be opened.
///
/// **A spawned child outlives the program** (D11): neither dropping the
/// `Child` nor the program's end stops it, as with `Command::spawn`. An
/// input `Text` is written on a thread of its own, which the program's end
/// does not wait for either.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    program: &str,
    args: crate::block::List<crate::block::Text>,
    dir: &str,
    env: crate::block::List<(crate::block::Text, crate::block::Text)>,
    env_remove: crate::block::List<crate::block::Text>,
    env_clear: bool,
    stdin: Input,
    stdout: Stream,
    stderr: Stream,
) -> Result<Child, IoError> {
    command_spawn(
        program, args, dir, env, env_remove, env_clear, stdin, stdout, stderr, false,
    )
}

/// **`process::Command::spawn`'s platform call** (ADR-process-command-v1
/// D3): `spawn` with `group`, whose child `kill` ends as a group. `std`'s
/// own.
#[allow(clippy::too_many_arguments)]
pub fn command_spawn(
    program: &str,
    args: crate::block::List<crate::block::Text>,
    dir: &str,
    env: crate::block::List<(crate::block::Text, crate::block::Text)>,
    env_remove: crate::block::List<crate::block::Text>,
    env_clear: bool,
    stdin: Input,
    stdout: Stream,
    stderr: Stream,
    group: bool,
) -> Result<Child, IoError> {
    let named = program.to_string();
    let (found, environment) = prepared(program, env, env_remove, env_clear)?;
    let stdin_handle = stdin.stdio()?;
    let Outputs {
        stdout,
        stderr,
        out,
        err,
    } = outputs(stdout, stderr)?;
    let started = Instant::now();
    // Before a child starts (ADR-output-buffering-v1 D3.4).
    crate::io::out_point();
    let mut command = OsCommand::new(found);
    if let Some(environment) = environment {
        command.env_clear().envs(environment);
    }
    #[cfg(unix)]
    if group {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .args(args)
        .current_dir(dir)
        .env_remove(crate::env::EXE_VAR)
        .env_remove(crate::env::MAIN_VAR)
        .env_remove(crate::env::SHOWN_VAR)
        .stdin(stdin_handle)
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .map_err(|e| IoError::of(e, &named))?;
    // The pipes' writing ends are the child's alone from here (see `started`).
    drop(command);
    if let (Input::Text(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        // The text crosses to the thread as Rust's (D8, D9).
        let text = String::from(text);
        std::thread::spawn(move || {
            let _ = pipe.write_all(text.as_bytes());
        });
    }
    let stdout = Some(drained(out));
    let stderr = Some(drained(err));
    Ok(Child {
        pid: i64::from(child.id()),
        group,
        named,
        started,
        child: Some(child),
        stdout,
        stderr,
        status: None,
    })
}

/// An exit status as `Output::code` says it: the code, or `-1` where the
/// program was ended by a signal (ADR-243 D2).
fn code_of(status: std::process::ExitStatus) -> i64 {
    status.code().map(i64::from).unwrap_or(-1)
}

impl Child {
    /// The operating system's process id (ADR-243 D11).
    pub fn id(&self) -> i64 {
        self.pid
    }

    /// The exit code where the program has ended, `-1` where a signal ended
    /// it; nothing while it runs. It does not wait.
    pub fn try_wait(&mut self) -> Result<Option<i32>, IoError> {
        if self.status.is_none()
            && let Some(child) = self.child.as_mut()
        {
            self.status = child.try_wait().map_err(|e| IoError::of(e, &self.named))?;
        }
        Ok(self.status.map(|status| status.code().unwrap_or(-1)))
    }

    /// End the program (SIGKILL on Unix). One that has ended already is no
    /// failure.
    pub fn kill(&mut self) -> Result<(), IoError> {
        if self.status.is_some() {
            return Ok(());
        }
        if self.group
            && let Some(child) = self.child.as_ref()
        {
            child_usage::kill_group(child.id());
            return Ok(());
        }
        match self.child.as_mut() {
            Some(child) => match child.kill() {
                Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => Ok(()),
                killed => killed.map_err(|e| IoError::of(e, &self.named)),
            },
            None => Ok(()),
        }
    }

    /// Wait for the program to end and hand back what it said, its two
    /// streams read lossily. The wait gives the thread up, as `run`'s does
    /// (ADR-243 D3). The processor times and `max_rss_kib` are the child's
    /// where this wait is the one that saw it end, zero and `null` where
    /// `try_wait` saw it first.
    pub async fn wait(&mut self) -> Result<Output, IoError> {
        let named = self.named.clone();
        let started = self.started;
        let child = self.child.take();
        let known = self.status;
        let stdout = self.stdout.take();
        let stderr = self.stderr.take();
        let finished = crate::rt::io::beside(move || {
            let stdout = stdout
                .map(|t| t.join().unwrap_or_default())
                .unwrap_or_default();
            let stderr = stderr
                .map(|t| t.join().unwrap_or_default())
                .unwrap_or_default();
            let waited = match (known, child) {
                (None, Some(child)) => Some(child_usage::wait(child)?),
                (_, Some(mut child)) => {
                    child.wait()?;
                    None
                }
                (_, None) => None,
            };
            Ok((stdout, stderr, waited, started.elapsed()))
        })
        .await
        .map_err(|e| IoError::of(e, &named))?;
        let (stdout, stderr, waited, elapsed) = finished;
        let status = match (waited, known) {
            (Some(waited), _) => waited.status,
            (None, Some(status)) => status,
            (None, None) => {
                return Err(IoError::Other(format!("{named}: waited for twice")));
            }
        };
        self.status = Some(status);
        Ok(Output {
            code: code_of(status),
            ok: status.success(),
            stdout: crate::block::Text::from(String::from_utf8_lossy(&stdout).into_owned()),
            stderr: crate::block::Text::from(String::from_utf8_lossy(&stderr).into_owned()),
            elapsed,
            user_time: waited.map_or(Duration::ZERO, |w| w.user_time),
            system_time: waited.map_or(Duration::ZERO, |w| w.system_time),
            max_rss_kib: waited.and_then(|w| w.max_rss_kib),
            timed_out: false,
        })
    }

    /// **`child.wait(within: d)`** (ADR-external-waits-v1 D1, D4): [`wait`]
    /// once the program has ended, or [`crate::task::TimedOut`] once `d` has
    /// passed first. Running out leaves the child where it was, running and
    /// held here, so a `kill` and a later `wait` reach it. Whether it ended is
    /// asked of the system between pauses that grow to 50 ms, so the wait
    /// gives the thread up and holds no worker; one that saw it end hands
    /// back the times `try_wait` leaves (zero, `null`).
    ///
    /// [`wait`]: Child::wait
    #[cfg(feature = "async-io")]
    pub async fn wait_within(
        &mut self,
        within: crate::time::Duration,
    ) -> Result<Output, crate::net::ReadFailed> {
        let deadline = Instant::now() + within;
        let mut pause = Duration::from_millis(1);
        loop {
            if self.child.is_none() || self.try_wait()?.is_some() {
                return Ok(self.wait().await?);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(crate::net::ReadFailed::TimedOut(crate::task::TimedOut));
            }
            crate::time::sleep(pause.min(left)).await;
            pause = (pause * 2).min(Duration::from_millis(50));
        }
    }
}

// **`exit` throws `Exit`, a fatal error** ([ADR-345](../../../docs/specification/adr/adr-345.md)).
//
// It travels in the error channel like any error, so every frame it leaves
// runs its cleanups as at a `return`. A `catch` takes it only in an arm that
// names it (the compiler writes the pass-through). Arriving at the end of
// `main`, the emitted `fn main` hands the outcome to [`ended`] after the
// runtime finished its drain, and the process ends with the code (D4).

/// What `process::exit(code)` throws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Code(i64),
}

impl std::fmt::Display for Exit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Exit::Code(code) => write!(f, "the program ends with exit code {code}"),
        }
    }
}

impl std::error::Error for Exit {}

/// Throw [`Exit`] with `code`. A code outside `0..=255` is an unrecoverable
/// error (ADR-343 D4). It never comes back (ADR-never-v1 D8), so what it
/// hands back where it does not fail is [`crate::Never`], of which no value exists.
pub fn exit(code: i64) -> Result<crate::Never, Exit> {
    if !(0..=255).contains(&code) {
        panic!("process::exit: the exit code {code} is not in 0..=255");
    }
    Err(Exit::Code(code))
}

/// Whether a failure channel holds an [`Exit`], and its code.
///
/// `exit_code` is an `Exit`'s, which ends `main` without a message;
/// `fatal_code` is any fatal error's (ADR-345 D1): an `Exit`'s code, `1` for a
/// program's own `impl Fatal for T` (D4) - what a detached task's fatal error
/// sets at `main`'s end and what a supervisor does not restart (ADR-346 D6, D7).
pub trait Ending {
    fn exit_code(&self) -> Option<i32>;
    fn fatal_code(&self) -> Option<i32> {
        self.exit_code()
    }
}

type EndingProbe = fn(&(dyn std::error::Error + 'static)) -> Option<i32>;

/// One registered type's two questions: its exit code and its fatal code.
struct FatalProbe {
    exit: EndingProbe,
    fatal: EndingProbe,
}

/// The program's own fatal types, and its error sums with a fatal member, for
/// the opaque channel, which cannot ask a trait: `main` registers each before
/// its first statement.
static FATAL: std::sync::Mutex<Vec<FatalProbe>> = std::sync::Mutex::new(Vec::new());

/// **Register a program's fatal type** (ADR-345 D1) so that a box holding it
/// is known to be fatal. A sum that holds an `Exit` is registered too, so that
/// a box holding the sum still ends `main` with the code (ADR-345 D4, #1820).
pub fn fatal<T: Ending + std::error::Error + 'static>() {
    FATAL
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(FatalProbe {
            exit: |error| error.downcast_ref::<T>().and_then(Ending::exit_code),
            fatal: |error| error.downcast_ref::<T>().and_then(Ending::fatal_code),
        });
}

fn registered_fatal(error: &(dyn std::error::Error + 'static)) -> Option<i32> {
    let probes = FATAL.lock().unwrap_or_else(|e| e.into_inner());
    probes.iter().find_map(|probe| (probe.fatal)(error))
}

fn registered_exit(error: &(dyn std::error::Error + 'static)) -> Option<i32> {
    let probes = FATAL.lock().unwrap_or_else(|e| e.into_inner());
    probes.iter().find_map(|probe| (probe.exit)(error))
}

impl Ending for Exit {
    fn exit_code(&self) -> Option<i32> {
        match self {
            Exit::Code(code) => Some(*code as i32),
        }
    }
}

impl<E: Ending> Ending for crate::error::Thrown<E> {
    fn exit_code(&self) -> Option<i32> {
        self.held().exit_code()
    }

    fn fatal_code(&self) -> Option<i32> {
        self.held().fatal_code()
    }
}

/// The opaque channel: an `Exit` inside it, as itself or thrown, still ends the
/// program with its code (ADR-346 D5: a joined task's `Exit` arrives this way).
impl Ending for Box<dyn std::error::Error> {
    fn exit_code(&self) -> Option<i32> {
        if let Some(exit) = self.downcast_ref::<Exit>() {
            return exit.exit_code();
        }
        let inner = opened(&**self);
        if let Some(exit) = inner.downcast_ref::<Exit>() {
            return exit.exit_code();
        }
        if let Some(known) = known(inner) {
            return known.exit_code();
        }
        let error: &(dyn std::error::Error + 'static) = &**self;
        registered_exit(error).or_else(|| registered_exit(inner))
    }

    fn fatal_code(&self) -> Option<i32> {
        let error: &(dyn std::error::Error + 'static) = &**self;
        let inner = opened(error);
        if let Some(exit) = inner.downcast_ref::<Exit>() {
            return exit.exit_code();
        }
        if let Some(known) = known(inner) {
            return known.fatal_code();
        }
        registered_fatal(error).or_else(|| registered_fatal(inner))
    }
}

/// The error under a [`crate::error::Raised`] envelope, or the error itself.
fn opened<'a>(
    error: &'a (dyn std::error::Error + 'static),
) -> &'a (dyn std::error::Error + 'static) {
    match error.downcast_ref::<crate::error::Raised>() {
        Some(raised) => raised.inner(),
        None => error,
    }
}

/// `std`'s own carriers of a fatal error: a supervisor's hand-over (ADR-346
/// D7) and an error that crossed from the pool.
fn known<'a>(error: &'a (dyn std::error::Error + 'static)) -> Option<&'a dyn Ending> {
    if let Some(handed) = error.downcast_ref::<crate::supervisor::Handed>() {
        return Some(handed);
    }
    if let Some(stopped) = error.downcast_ref::<crate::supervisor::Stopped>() {
        return Some(stopped);
    }
    if let Some(carried) = error.downcast_ref::<crate::task::Carried>() {
        return Some(carried);
    }
    None
}

/// `main`'s outcome after the runtime finished: an `Exit` ends the process with
/// its code; anything else is handed back for the usual end.
pub fn ended<T, E: Ending>(outcome: Result<T, E>) -> Result<T, E> {
    if let Err(error) = &outcome
        && let Some(code) = error.exit_code()
    {
        std::process::exit(code);
    }
    outcome
}
