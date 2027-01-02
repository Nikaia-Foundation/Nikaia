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
    /// The writing end of a pipe to the next part of a joined command.
    Pipe(std::io::PipeWriter),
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
            Sink::Pipe(pipe) => {
                let second = match twice {
                    true => Some(Stdio::from(pipe.try_clone().map_err(cloned)?)),
                    false => None,
                };
                (Stdio::from(pipe), second, None)
            }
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
    outputs_of(stdout.sink()?, stderr.sink()?)
}

/// Both output streams opened, `None` for one that goes where the other
/// goes; not both `None`.
fn outputs_of(out: Option<Sink>, err: Option<Sink>) -> Result<Outputs, IoError> {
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
    stop: Option<&Stop>,
) -> std::io::Result<Ran> {
    let started = Instant::now();
    // Before a child starts (ADR-output-buffering-v1 D3.4).
    crate::io::out_point();
    // This thread waits for it.
    crate::rt::stack::rest();
    let mut command = OsCommand::new(program);
    crate::rt::stack::for_child(&mut command);
    if let Some(environment) = environment {
        command.env_clear().envs(environment);
    }
    // The launcher's variables are this program's, not its child's
    // (ADR-program-path-1 D3).
    command
        .env_remove(crate::env::EXE_VAR)
        .env_remove(crate::env::MAIN_VAR)
        .env_remove(crate::env::SHOWN_VAR)
        .env_remove(crate::env::RUNTIME_FILE_VAR);
    #[cfg(unix)]
    if within.is_some() || streams.group || stop.is_some() {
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
    if let Some(stop) = stop {
        stop.enlist(child.id());
    }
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
    // A `kill` of the spawned whole reaches only a child not yet reaped,
    // so its id cannot have been taken over.
    if let Some(stop) = stop {
        let ended = child_usage::cap::wait_unreaped(&child);
        stop.forget(child.id());
        ended?;
    }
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
    let finished = crate::rt::io::beside(move || {
        started(&found, &args, &dir, environment, within, streams, None)
    })
    .await
    .map_err(|e| IoError::of(e, &named))?;
    output_of(&named, finished)
}

/// What a program that ran answers (ADR-243 D2): its code, `ok` and both
/// streams, which must be UTF-8.
fn output_of(named: &str, finished: Ran) -> Result<Output, IoError> {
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

// **Joined commands** (ADR-process-command-v1 D2, D4, ADR-platform-layer-v1):
// a pipe between two children and a stream shared by several are the
// platform's. `command_join` plans the whole first - every program found,
// every environment checked, every file and pipe opened - so a whole that
// cannot start starts nothing (ADR-243 D7); then runs it beside the task,
// the two parts of a pipe at once, those of `and` and `or` one after the
// other; then answers it. What a part answers, whether the next part of
// `and` / `or` runs and what the whole answers are decided in Nikaia
// (`runtime/process_command.nika`'s `command_piped_ok`, `command_runs_next`,
// `command_piped`, `command_followed`).

/// Where a part's standard input comes from where it sets none of its own.
enum GivenIn {
    Closed,
    Inherited,
    Read(std::io::PipeReader),
    File(std::fs::File),
}

/// Where a part's output stream goes where it sets none of its own: a
/// capture of the part's own (with a `Tee`'s file), the caller's stream,
/// the null device, a file or a pipe, or where the other stream goes.
enum Opened {
    Captured(Option<std::fs::File>),
    Inherited,
    Discarded,
    File(std::fs::File),
    Pipe(std::io::PipeWriter),
    Other,
}

/// What the whole hands each part.
struct Given {
    stdin: GivenIn,
    stdout: Opened,
    stderr: Opened,
}

fn cloned_handle(e: std::io::Error) -> IoError {
    IoError::of(e, "a stream")
}

impl GivenIn {
    fn try_clone(&self) -> Result<GivenIn, IoError> {
        Ok(match self {
            GivenIn::Closed => GivenIn::Closed,
            GivenIn::Inherited => GivenIn::Inherited,
            GivenIn::Read(pipe) => GivenIn::Read(pipe.try_clone().map_err(cloned_handle)?),
            GivenIn::File(file) => GivenIn::File(file.try_clone().map_err(cloned_handle)?),
        })
    }

    fn stdio(self) -> Stdio {
        match self {
            GivenIn::Closed => Stdio::null(),
            GivenIn::Inherited => Stdio::inherit(),
            GivenIn::Read(pipe) => Stdio::from(pipe),
            GivenIn::File(file) => Stdio::from(file),
        }
    }
}

impl Opened {
    /// `stream` opened for the slot `stdout` says; into itself is refused
    /// (D2).
    fn of(stream: Stream, stdout: bool) -> Result<Opened, IoError> {
        Ok(match stream {
            Stream::Captured => Opened::Captured(None),
            Stream::Tee(path) => Opened::Captured(Some(written(path, false)?)),
            Stream::Inherited => Opened::Inherited,
            Stream::Discarded => Opened::Discarded,
            Stream::File(path) => Opened::File(written(path, false)?),
            Stream::Append(path) => Opened::File(written(path, true)?),
            Stream::IntoStderr if stdout => Opened::Other,
            Stream::IntoStdout if !stdout => Opened::Other,
            Stream::IntoStdout | Stream::IntoStderr => {
                return Err(IoError::Other(
                    "a stream of a program is sent into itself".to_string(),
                ));
            }
        })
    }

    fn try_clone(&self) -> Result<Opened, IoError> {
        Ok(match self {
            Opened::Captured(tee) => Opened::Captured(match tee {
                Some(file) => Some(file.try_clone().map_err(cloned_handle)?),
                None => None,
            }),
            Opened::Inherited => Opened::Inherited,
            Opened::Discarded => Opened::Discarded,
            Opened::File(file) => Opened::File(file.try_clone().map_err(cloned_handle)?),
            Opened::Pipe(pipe) => Opened::Pipe(pipe.try_clone().map_err(cloned_handle)?),
            Opened::Other => Opened::Other,
        })
    }

    /// The stream as `outputs` takes it, `None` where the other one goes.
    fn sink(self) -> Result<Option<Sink>, IoError> {
        Ok(Some(match self {
            Opened::Captured(tee) => piped(tee)?,
            Opened::Inherited => Sink::Inherited,
            Opened::Discarded => Sink::Discarded,
            Opened::File(file) => Sink::File(file),
            Opened::Pipe(pipe) => Sink::Pipe(pipe),
            Opened::Other => return Ok(None),
        }))
    }
}

/// A whole planned: each part found, opened and wired.
enum Plan {
    Part(Box<PlannedPart>),
    Joined {
        /// `None` for a pipe, `Some(true)` for `and`, `Some(false)` for `or`.
        and: Option<bool>,
        first: Box<Plan>,
        next: Box<Plan>,
        within: Option<Duration>,
        /// The whole's input text and the pipe its parts read it from.
        feed: Option<(std::io::PipeWriter, String)>,
    },
}

/// One program of a whole, ready to start.
struct PlannedPart {
    named: String,
    found: PathBuf,
    args: Vec<String>,
    dir: String,
    environment: Option<Vec<(OsString, OsString)>>,
    within: Option<Duration>,
    streams: Streams,
}

/// How a whole ran: each part's end, `None` for one the deadline left
/// unstarted, and the next part of `and` / `or` only where it ran.
enum Done {
    Part {
        named: String,
        ran: Option<Ran>,
        /// Not started because the spawned whole was killed first.
        killed: bool,
    },
    Joined {
        and: Option<bool>,
        first: Box<Done>,
        next: Option<Box<Done>>,
    },
}

/// `c`, whose links `settled` has handed to its parts, planned with what
/// its whole gives it.
fn planned(c: &Command, given: Given) -> Result<Plan, IoError> {
    use crate::runtime::Join;
    let and = match c.how {
        Join::Alone => return planned_part(c, given),
        Join::Pipe => None,
        Join::And => Some(true),
        Join::Or => Some(false),
    };
    let mut given = given;
    let mut feed = None;
    match &c.stdin {
        Input::Closed => {}
        Input::Inherited => given.stdin = GivenIn::Inherited,
        Input::File(path) => {
            let path = String::from(path.clone());
            given.stdin =
                GivenIn::File(std::fs::File::open(&path).map_err(|e| IoError::of(e, &path))?);
        }
        Input::Text(text) => {
            let (pipe, writer) = std::io::pipe().map_err(|e| IoError::of(e, "a pipe"))?;
            feed = Some((writer, String::from(text.clone())));
            given.stdin = GivenIn::Read(pipe);
        }
    }
    if c.stdout == Stream::IntoStderr && c.stderr == Stream::IntoStdout {
        return Err(IoError::Other(
            "each output stream of a program is sent into the other".to_string(),
        ));
    }
    if c.stdout != Stream::Captured {
        given.stdout = Opened::of(c.stdout.clone(), true)?;
    }
    if c.stderr != Stream::Captured {
        given.stderr = Opened::of(c.stderr.clone(), false)?;
    }
    // Into the other stream: that one as the whole has it, or each part's
    // own where the whole captures it.
    if matches!(given.stdout, Opened::Other) && !matches!(given.stderr, Opened::Captured(_)) {
        given.stdout = given.stderr.try_clone()?;
    }
    if matches!(given.stderr, Opened::Other) && !matches!(given.stdout, Opened::Captured(_)) {
        given.stderr = given.stdout.try_clone()?;
    }
    let (first, next) = match (c.steps.first(), c.steps.get(1)) {
        (Some(first), Some(next)) => (first, next),
        _ => {
            return Err(IoError::Other(format!(
                "{}: a joined command without its two parts",
                c.program
            )));
        }
    };
    let (first, next) = match and {
        None => {
            let (pipe, writer) = std::io::pipe().map_err(|e| IoError::of(e, "a pipe"))?;
            let to_first = Given {
                stdin: given.stdin,
                stdout: Opened::Pipe(writer),
                stderr: given.stderr.try_clone()?,
            };
            let to_next = Given {
                stdin: GivenIn::Read(pipe),
                stdout: given.stdout,
                stderr: given.stderr,
            };
            (planned(first, to_first)?, planned(next, to_next)?)
        }
        Some(_) => {
            let to_first = Given {
                stdin: given.stdin.try_clone()?,
                stdout: given.stdout.try_clone()?,
                stderr: given.stderr.try_clone()?,
            };
            (planned(first, to_first)?, planned(next, given)?)
        }
    };
    Ok(Plan::Joined {
        and,
        first: Box::new(first),
        next: Box::new(next),
        within: c.within,
        feed,
    })
}

/// One program of a whole: its own streams where it sets them, else what
/// the whole gives it.
fn planned_part(c: &Command, given: Given) -> Result<Plan, IoError> {
    let named = String::from(c.program.clone());
    let (found, environment) =
        prepared(&c.program, c.env.clone(), c.env_remove.clone(), c.env_clear)?;
    let (stdin, stdin_handle) = match &c.stdin {
        Input::Closed => (Input::Closed, given.stdin.stdio()),
        Input::Text(text) => (
            Input::Text(crate::block::Text::from(String::from(text.clone()))),
            Stdio::piped(),
        ),
        own => (Input::Closed, own.stdio()?),
    };
    if c.stdout == Stream::IntoStderr && c.stderr == Stream::IntoStdout {
        return Err(IoError::Other(
            "each output stream of a program is sent into the other".to_string(),
        ));
    }
    let out = match c.stdout {
        Stream::Captured => given.stdout,
        ref own => Opened::of(own.clone(), true)?,
    };
    let err = match c.stderr {
        Stream::Captured => given.stderr,
        ref own => Opened::of(own.clone(), false)?,
    };
    let outputs = match (out.sink()?, err.sink()?) {
        (None, None) => {
            return Err(IoError::Other(
                "each output stream of a program is sent into the other".to_string(),
            ));
        }
        (out, err) => outputs_of(out, err)?,
    };
    Ok(Plan::Part(Box::new(PlannedPart {
        named,
        found,
        args: c.args.iter().map(|arg| String::from(arg.clone())).collect(),
        dir: String::from(c.dir.clone()),
        environment,
        within: c.within,
        streams: Streams {
            stdin,
            stdin_handle,
            outputs,
            group: c.group,
        },
    })))
}

/// The sooner of two deadlines.
fn sooner(a: Option<Instant>, b: Option<Instant>) -> Option<Instant> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// The plan run beside the task, to the end of every part it starts.
fn ran_plan(plan: Plan, deadline: Option<Instant>, stop: Option<&Stop>) -> Result<Done, IoError> {
    match plan {
        Plan::Part(part) => {
            let PlannedPart {
                named,
                found,
                args,
                dir,
                environment,
                within,
                streams,
            } = *part;
            let deadline = sooner(deadline, within.map(|span| Instant::now() + span));
            let within = match deadline {
                Some(at) => match at.checked_duration_since(Instant::now()) {
                    Some(left) if !left.is_zero() => Some(left),
                    _ => {
                        return Ok(Done::Part {
                            named,
                            ran: None,
                            killed: false,
                        });
                    }
                },
                None => None,
            };
            if stop.is_some_and(Stop::killed) {
                return Ok(Done::Part {
                    named,
                    ran: None,
                    killed: true,
                });
            }
            let ran = started(&found, &args, &dir, environment, within, streams, stop)
                .map_err(|e| IoError::of(e, &named))?;
            Ok(Done::Part {
                named,
                ran: Some(ran),
                killed: false,
            })
        }
        Plan::Joined {
            and,
            first,
            next,
            within,
            feed,
        } => {
            let deadline = sooner(deadline, within.map(|span| Instant::now() + span));
            let writer = feed.map(|(mut pipe, text)| {
                std::thread::spawn(move || {
                    let _ = pipe.write_all(text.as_bytes());
                })
            });
            let done = match and {
                None => std::thread::scope(|scope| {
                    let beside = scope.spawn(move || ran_plan(*first, deadline, stop));
                    let next = ran_plan(*next, deadline, stop);
                    let first = beside.join().unwrap_or_else(|_| {
                        Err(IoError::Other("a part of a pipe panicked".to_string()))
                    });
                    Ok(Done::Joined {
                        and,
                        first: Box::new(first?),
                        next: Some(Box::new(next?)),
                    })
                }),
                Some(and_then) => {
                    let first = ran_plan(*first, deadline, stop)?;
                    let next = if crate::runtime::command_runs_next(and_then, first.ok()) {
                        Some(Box::new(ran_plan(*next, deadline, stop)?))
                    } else {
                        None
                    };
                    Ok(Done::Joined {
                        and,
                        first: Box::new(first),
                        next,
                    })
                }
            };
            if let Some(writer) = writer {
                let _ = writer.join();
            }
            done
        }
    }
}

/// Whether a part ended on a signal that says the next part of its pipe
/// stopped reading (SIGPIPE): no failure of its own (D4).
fn broken_pipe(status: std::process::ExitStatus) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal() == Some(13)
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        false
    }
}

impl Done {
    /// Whether it succeeded, as its whole decides (D4).
    fn ok(&self) -> bool {
        match self {
            Done::Part { ran, .. } => ran.as_ref().is_some_and(|ran| ran.waited.status.success()),
            Done::Joined {
                and: None,
                first,
                next: Some(next),
            } => crate::runtime::command_piped_ok(first.ok(), first.broken(), next.ok()),
            Done::Joined { first, next, .. } => next.as_ref().map_or(first.ok(), |next| next.ok()),
        }
    }

    /// Whether its last program ended because its output was no longer read.
    fn broken(&self) -> bool {
        match self {
            Done::Part { ran, .. } => ran
                .as_ref()
                .is_some_and(|ran| broken_pipe(ran.waited.status)),
            Done::Joined { first, next, .. } => {
                next.as_ref().map_or(first.broken(), |next| next.broken())
            }
        }
    }

    /// What it answers, on the task again (D4).
    fn answered(self) -> Result<Output, IoError> {
        match self {
            Done::Part {
                named,
                ran: None,
                killed,
            } => Ok(Output {
                code: -1,
                ok: false,
                stdout: crate::block::Text::from(String::new()),
                stderr: crate::block::Text::from(if killed {
                    format!("{named}: not started, the command was killed\n")
                } else {
                    format!("{named}: not started, the deadline had passed\n")
                }),
                elapsed: Duration::ZERO,
                user_time: Duration::ZERO,
                system_time: Duration::ZERO,
                max_rss_kib: None,
                timed_out: !killed,
            }),
            Done::Part {
                named,
                ran: Some(ran),
                ..
            } => output_of(&named, ran),
            Done::Joined { and, first, next } => {
                let broken = first.broken();
                let first = first.answered()?;
                match (and, next) {
                    (_, None) => Ok(first),
                    (None, Some(next)) => Ok(crate::runtime::command_piped(
                        &first,
                        &next.answered()?,
                        broken,
                    )),
                    (Some(_), Some(next)) => {
                        Ok(crate::runtime::command_followed(&first, &next.answered()?))
                    }
                }
            }
        }
    }
}

/// **A joined command's platform call** (ADR-process-command-v1 D2, D4,
/// ADR-platform-layer-v1): `whole`, its links handed to its parts by
/// `settled`, planned, run and answered. `std`'s own.
pub async fn command_join(whole: &Command) -> Result<Output, IoError> {
    let given = Given {
        stdin: GivenIn::Closed,
        stdout: Opened::Captured(None),
        stderr: Opened::Captured(None),
    };
    let plan = planned(whole, given)?;
    let named = String::from(whole.program.clone());
    let done = crate::rt::io::beside(move || Ok(ran_plan(plan, None, None)))
        .await
        .map_err(|e| IoError::of(e, &named))??;
    done.answered()
}

/// **The steps of a spawned joined command still running** (ADR-process-command-v1
/// D3, D4): each starts in a process group of its own and is named here
/// while it runs, so `kill` ends every step as a group, and a step not yet
/// started then starts no more. A step is forgotten before it is reaped, so
/// its id is never taken over while it is named.
#[derive(Debug, Default)]
struct Stop {
    state: std::sync::Mutex<Stopped>,
}

#[derive(Debug, Default)]
struct Stopped {
    running: Vec<u32>,
    first: Option<u32>,
    killed: bool,
}

impl Stop {
    fn state(&self) -> std::sync::MutexGuard<'_, Stopped> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn enlist(&self, pid: u32) {
        let mut state = self.state();
        if state.killed {
            child_usage::kill_group(pid);
        }
        state.first.get_or_insert(pid);
        state.running.push(pid);
    }

    fn forget(&self, pid: u32) {
        self.state().running.retain(|&running| running != pid);
    }

    fn killed(&self) -> bool {
        self.state().killed
    }

    fn kill(&self) {
        let mut state = self.state();
        state.killed = true;
        for &pid in &state.running {
            child_usage::kill_group(pid);
        }
    }
}

/// **A joined command spawned** (ADR-process-command-v1 D3, D4,
/// ADR-platform-layer-v1): `whole`, its links handed to its parts by
/// `settled`, planned and run on a thread of its own; the `Child` handed
/// back answers for every step, as the joined run does. It returns once the
/// first step has started (its id is the child's), or with the error where
/// none could. `std`'s own.
pub fn command_spawn_join(whole: &Command) -> Result<Child, IoError> {
    let given = Given {
        stdin: GivenIn::Closed,
        stdout: Opened::Captured(None),
        stderr: Opened::Captured(None),
    };
    let plan = planned(whole, given)?;
    let named = String::from(whole.program.clone());
    let stop = std::sync::Arc::new(Stop::default());
    let started = Instant::now();
    let run = {
        let stop = stop.clone();
        std::thread::spawn(move || ran_plan(plan, None, Some(&stop)))
    };
    let mut pause = Duration::from_micros(50);
    let pid = loop {
        if let Some(pid) = stop.state().first {
            break i64::from(pid);
        }
        if run.is_finished() {
            match run.join() {
                Ok(Err(e)) => return Err(e),
                Ok(Ok(done)) => {
                    let done = done.answered()?;
                    return Ok(Child::joined(named, started, -1, stop, Some(done)));
                }
                Err(_) => {
                    return Err(IoError::Other(format!(
                        "{named}: a joined command panicked"
                    )));
                }
            }
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_millis(5));
    };
    let mut child = Child::joined(named, started, pid, stop, None);
    if let Some(joined) = child.joined.as_mut() {
        joined.run = Some(run);
    }
    Ok(child)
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

/// **Where `process::command(program, ..)` would start `program` from**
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
    /// The steps of a joined command, where it is one.
    joined: Option<Joined>,
}

/// What a spawned joined command holds: the steps to `kill`, the thread
/// running them, and how they ended once that is known.
#[derive(Debug)]
struct Joined {
    stop: std::sync::Arc<Stop>,
    run: Option<std::thread::JoinHandle<Result<Done, IoError>>>,
    done: Option<Output>,
}

/// The pipe read to its end on a thread of its own; what could not be read
/// is left out.
fn drained(pipe: Option<Reading>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || pipe.map_or(Vec::new(), |pipe| pipe.drained().unwrap_or_default()))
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
    // This thread waits for it.
    crate::rt::stack::rest();
    let mut command = OsCommand::new(found);
    crate::rt::stack::for_child(&mut command);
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
        .env_remove(crate::env::RUNTIME_FILE_VAR)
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
        joined: None,
    })
}

/// An exit status as `Output::code` says it: the code, or `-1` where the
/// program was ended by a signal (ADR-243 D2).
fn code_of(status: std::process::ExitStatus) -> i64 {
    status.code().map(i64::from).unwrap_or(-1)
}

impl Child {
    /// A joined command's child, its first step's id as its own.
    fn joined(
        named: String,
        started: Instant,
        pid: i64,
        stop: std::sync::Arc<Stop>,
        done: Option<Output>,
    ) -> Child {
        Child {
            named,
            pid,
            group: true,
            started,
            child: None,
            stdout: None,
            stderr: None,
            status: None,
            joined: Some(Joined {
                stop,
                run: None,
                done,
            }),
        }
    }

    /// The operating system's process id (ADR-243 D11).
    pub fn id(&self) -> i64 {
        self.pid
    }

    /// The exit code where the program has ended, `-1` where a signal ended
    /// it; nothing while it runs. It does not wait.
    pub fn try_wait(&mut self) -> Result<Option<i32>, IoError> {
        if let Some(joined) = self.joined.as_mut() {
            if joined.done.is_none() && joined.run.as_ref().is_some_and(|run| run.is_finished()) {
                let run = joined.run.take();
                joined.done = run
                    .map(|run| {
                        run.join().unwrap_or_else(|_| {
                            Err(IoError::Other(format!(
                                "{}: a joined command panicked",
                                self.named
                            )))
                        })
                    })
                    .transpose()?
                    .map(Done::answered)
                    .transpose()?;
            }
            // An exit code fits `i32`, as `try_wait` of one program hands it.
            return Ok(joined
                .done
                .as_ref()
                .map(|done| i32::try_from(done.code).unwrap_or(-1)));
        }
        if self.status.is_none()
            && let Some(child) = self.child.as_mut()
        {
            self.status = child.try_wait().map_err(|e| IoError::of(e, &self.named))?;
        }
        Ok(self.status.map(|status| status.code().unwrap_or(-1)))
    }

    /// End the program (SIGKILL on Unix). One that has ended already is no
    /// failure. One spawned with `group: true` is ended with its whole
    /// process group on Unix (ADR-host-primitives-v1 D3).
    pub fn kill(&mut self) -> Result<(), IoError> {
        if let Some(joined) = self.joined.as_ref() {
            joined.stop.kill();
            return Ok(());
        }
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
        if let Some(joined) = self.joined.as_mut() {
            let named = self.named.clone();
            if let Some(done) = joined.done.take() {
                return Ok(done);
            }
            let Some(run) = joined.run.take() else {
                return Err(IoError::Other(format!("{named}: waited for twice")));
            };
            let panicked = named.clone();
            let done = crate::rt::io::beside(move || {
                Ok(run.join().unwrap_or_else(|_| {
                    Err(IoError::Other(format!(
                        "{panicked}: a joined command panicked"
                    )))
                }))
            })
            .await
            .map_err(|e| IoError::of(e, &named))??;
            return done.answered();
        }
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

    /// **`child.wait_timeout(d)`** (ADR-host-primitives-v1 D3): the exit
    /// code once the program has ended, `-1` where a signal ended it, or
    /// nothing once `d` has passed first, the child left running and held
    /// here. Whether it ended is asked of the system between pauses that grow
    /// to 50 ms, so the wait gives the thread up.
    pub async fn wait_timeout(&mut self, d: crate::time::Duration) -> Result<Option<i32>, IoError> {
        let deadline = Instant::now() + d;
        let mut pause = Duration::from_millis(1);
        loop {
            if let Some(code) = self.try_wait()? {
                return Ok(Some(code));
            }
            if self.child.is_none() {
                return Ok(None);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            crate::time::sleep(pause.min(left)).await;
            pause = (pause * 2).min(Duration::from_millis(50));
        }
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
            if (self.child.is_none() && self.joined.is_none()) || self.try_wait()?.is_some() {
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
static FATAL: crate::rt::sync::Mutex<Vec<FatalProbe>> = crate::rt::sync::Mutex::new(Vec::new());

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
        fatal_in(&**self)
    }
}

fn fatal_in(error: &(dyn std::error::Error + 'static)) -> Option<i32> {
    let inner = opened(error);
    if let Some(exit) = inner.downcast_ref::<Exit>() {
        return exit.exit_code();
    }
    if let Some(known) = known(inner) {
        return known.fatal_code();
    }
    registered_fatal(error).or_else(|| registered_fatal(inner))
}

/// As [`Ending::fatal_code`], for what the code a function is handed failed
/// with (#6300).
pub fn fatal_held<S: crate::error::Held>(error: &S) -> Option<i32> {
    fatal_in(error.error())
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
