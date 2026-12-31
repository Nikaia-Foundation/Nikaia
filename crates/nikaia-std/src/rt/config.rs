//! The runtime configuration file, read at startup
//! ([ADR-303](../../../../docs/specification/adr/adr-303.md) D5).
//!
//! Four settings and no fifth. They are read when the program starts, by the
//! person running it on the machine it runs on - which is why they are *not*
//! `nikaia.toml` keys: a build-time value cannot be tuned by an operator, who
//! is not the person who compiled it. `nikaia.toml` keeps what the compiler
//! must know (`target`,
//! [ADR-037](../../../../docs/specification/adr/adr-037.md) D5) and nothing
//! else.
//!
//! | key | what it decides | default |
//! | :--- | :--- | :--- |
//! | `io-workers` | how many I/O threads run | `1` |
//! | `user-pool` | how large the pool for user code is; started at the first spawn, and at `1` never: the program's thread runs every task | `0` = as many as the machine has |
//! | `io-method` | which mechanism serves a file: `auto`, `uring`, `blocking` | `auto` |
//! | `cleanup-deadline` | how long shutdown drains before cancelling the rest | `30s` |
//!
//! `io-method`'s default is `auto` and it can be pinned - the same shape
//! `--ordering strict` has: the default decides, and a person may overrule it
//! to rule something out in the field. Pinning `uring` on a machine that has
//! no `io_uring` is a *failure to start*, not a silent fallback, because the
//! whole point of pinning is to find out.
//!
//! `cleanup-deadline` arrives here from `nikaia.toml`, where Part III 13.3 had
//! put it. How long a program waits at exit for pending cleanup
//! ([ADR-297](../../../../docs/specification/adr/adr-297.md) D6) is an
//! operating property.

use std::path::PathBuf;

/// The file's name and the variable that names one outright, chosen in
/// `runtime/run_config.nika`.
pub use crate::runtime::run_config::{Config, Method};
pub use crate::runtime::{CONFIG_FILE_NAME as FILE, CONFIG_VAR as PATH_VAR};

/// Read the file, wherever it is. Absent is not an error unless the operator
/// named it: a program with no configuration file runs on the defaults, and
/// littering one into an operator's directory to make that work would be the
/// wrong trade.
///
/// Which file it is (`config_file`) and what its text says (`config_read`) is
/// decided in `runtime/run_config.nika`; what is left here touches the
/// machine. The executable is the system's answer and not
/// `env::current_exe`, which under a launcher names `nikaia`.
pub fn load() -> Result<Config, String> {
    let file = crate::runtime::run_config::config_file(
        std::env::var_os(PATH_VAR).map(PathBuf::from),
        crate::env::handed(crate::env::RUNTIME_FILE_VAR),
        std::env::current_exe().ok().as_deref(),
    );
    let Some(file) = file.filter(|file| file.named || file.path.is_file()) else {
        return Ok(crate::runtime::run_config::config_default());
    };
    let text = std::fs::read_to_string(&file.path)
        .map_err(|e| format!("reading {}: {e}", file.path.display()))?;
    let read = crate::runtime::run_config::config_read(&text);
    if read.refused.is_empty() {
        Ok(read.config)
    } else {
        Err(format!("in {}: {}", file.path.display(), read.refused))
    }
}
