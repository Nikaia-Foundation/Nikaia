//! `std::env` - the process's environment (Part III 17.1).

/// **The value of the environment variable `name`**, or nothing where it is
/// unset, not Unicode, or empty: the toolchain treats an empty variable as an
/// unset one, so a program never has to test for both.
pub fn var(name: &str) -> Option<crate::block::Text> {
    if launcher_var(name) {
        return None;
    }
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .map(crate::block::Text::from)
}

/// The directory for temporary files, as the system names it
/// (`std::env::temp_dir`): `TMPDIR` or `/tmp` on Unix.
pub fn temp_dir() -> crate::fs::Path {
    std::env::temp_dir()
}

/// **Every variable of the environment, as the operating system holds it**
/// (#1601): each name and value as raw bytes, in the order the system lists
/// them, a name with an empty value and bytes that are not Unicode included.
/// The one primitive under `env::vars`, which is Nikaia
/// (`runtime/env.nika`): the prefix, what is left out and the order are
/// decided there, not here.
pub(crate) fn pairs() -> Vec<(crate::bytes::Bytes, crate::bytes::Bytes)> {
    std::env::vars_os()
        .map(|(name, value)| {
            (
                crate::bytes::Bytes::from(name.into_encoded_bytes()),
                crate::bytes::Bytes::from(value.into_encoded_bytes()),
            )
        })
        .collect()
}

/// **The words the program was started with, as the operating system holds
/// them** (#2637): raw bytes, the program's own name first, bytes that are not
/// Unicode included. The one primitive under `cli::args`, which is Nikaia
/// (`runtime/cli.nika`, ADR-platform-layer-v1).
pub(crate) fn words() -> crate::block::List<crate::bytes::Bytes> {
    std::env::args_os()
        .map(|word| crate::bytes::Bytes::from(word.into_encoded_bytes()))
        .collect()
}

/// `env::vars(prefix)`: its Nikaia half, `runtime/env.nika` (#1601, ADR-397).
pub use crate::runtime::vars;

/// The launcher's variables a program does not see, `EXE_VAR`, `MAIN_VAR`,
/// `SHOWN_VAR` (#2449) and `RUNTIME_FILE_VAR` (#5342), and the test for them, `launcher_var`
/// (ADR-program-path-1 D3): their Nikaia half, `runtime/env.nika` (#2034).
pub use crate::runtime::{EXE_VAR, MAIN_VAR, RUNTIME_FILE_VAR, SHOWN_VAR, launcher_var};

/// **A privileged start ends here** ([ADR-397](../../../docs/specification/adr/adr-397.md)
/// D3): a program started with more rights than its caller (setuid, setgid,
/// file capabilities; crate `privileged-start`, which holds the `unsafe`)
/// writes one line on standard error, `runtime/env.nika`'s
/// `privileged_start_line`, and ends with status 1. The emitted `main`
/// calls it first, unless the build takes the environment as data from
/// outside (`[build] environment = "untrusted"`, D4). The exit is Rust's
/// because nothing of the program has started: no `main` to leave with
/// `process::Exit`.
pub fn stop_a_privileged_start() {
    if !privileged_start::privileged() {
        return;
    }
    let started = std::env::args_os().next().unwrap_or_default();
    let program = std::path::Path::new(&started)
        .file_name()
        .unwrap_or(&started)
        .to_string_lossy()
        .into_owned();
    eprintln!("{}", crate::runtime::privileged_start_line(&program));
    std::process::exit(1)
}

/// One of the launcher's variables, where it is set and not empty.
pub(crate) fn handed(name: &str) -> Option<crate::fs::Path> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(crate::fs::Path::from)
}

/// **The program that was started** (Part III 17.1, ADR-program-path-1 D1):
/// under `nikaia run` and `nikaia test` the `nikaia` that runs it, for a built
/// program the program itself; nothing where the system cannot name it.
pub fn current_exe() -> Option<crate::fs::Path> {
    handed(EXE_VAR).or_else(|| std::env::current_exe().ok())
}

/// **The file the program stands in as it was started** (Part III 17.1,
/// ADR-program-path-1 D2): under `nikaia run x.nika` the file `x.nika`, under
/// `nikaia run` in a project its entry point, under `nikaia test` the test's
/// file, for a built program the program itself; nothing where the system
/// cannot name it.
pub fn current_main() -> Option<crate::fs::Path> {
    handed(MAIN_VAR).or_else(|| std::env::current_exe().ok())
}
