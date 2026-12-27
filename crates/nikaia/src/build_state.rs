//! **What this process holds for its build** (ADR-platform-layer-v1 D2,
//! #4183): the settings the driver and the wrapper resolve once, before
//! anything reads them, and the library ledgers made once. Set and read
//! only: which ledger a build reads is `contracts.nika`'s `std_ledger_key`.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use nikaia_compiler::ty::Ledger;
use nikaia_std::block::names::{String, ToText, Vec};

use crate::contracts::{std_ledger_key, std_ledger_made, std_shipped};

/// The contracts `std` ships, embedded as the library ships them.
pub const STD: &str = include_str!("../../nikaia-std/std.contracts");

static PROGRAM_TRUST: Mutex<Vec<String>> = Mutex::new(Vec::new());
static PROGRAM_RACES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static BUILD_TARGET: Mutex<String> = Mutex::new(String::new());
static ENVIRONMENT_UNTRUSTED: AtomicBool = AtomicBool::new(false);
static RAW_SINKS_WARN: AtomicBool = AtomicBool::new(true);
static LEDGERS: Mutex<Vec<(String, &'static Ledger)>> = Mutex::new(Vec::new());

fn held<T>(of: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    of.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// [`STD`], for the crate's Nikaia.
pub fn std_text() -> &'static str {
    STD
}

/// The ledger `make` gives, made once per `key` and kept for the process.
/// `make` asks for no other one.
fn ledger_once(key: String, make: impl FnOnce() -> Ledger) -> &'static Ledger {
    let mut made = held(&LEDGERS);
    if let Some((_, ledger)) = made.iter().find(|(name, _)| *name == key) {
        return ledger;
    }
    let ledger: &'static Ledger = Box::leak(Box::new(make()));
    made.push((key, ledger));
    ledger
}

/// **`std`'s ledger under this build's settings**, each made once: which one
/// and how it is made are `contracts.nika`'s.
pub fn std_ledger() -> &'static Ledger {
    let shipped = ledger_once(String::new(), std_shipped);
    ledger_once(std_ledger_key(shipped), || std_ledger_made(shipped))
}

/// **The program's `[trust]`** (ADR-trust-v1 D1-D3), as the manifest reader
/// wrote it (`stdin`, `args`, `files`, `files:DIR`).
pub fn program_trust(trust: &[String]) {
    *held(&PROGRAM_TRUST) = trust.iter().cloned().collect();
}

/// What [`program_trust`] last set.
pub fn program_trust_table() -> Vec<String> {
    held(&PROGRAM_TRUST).clone()
}

/// **The program's `[races]`** (ADR-races-v1 D7), as the manifest reader
/// wrote it (`KIND:LEVEL`).
pub fn program_races(races: &[String]) {
    *held(&PROGRAM_RACES) = races.iter().cloned().collect();
}

/// What [`program_races`] last set.
pub fn program_races_table() -> Vec<String> {
    held(&PROGRAM_RACES).clone()
}

/// **The build's target** (`[build] target`, ADR-blocking-calls-v1 D4), by
/// its name (`wasm32-unknown`); empty for the host.
pub fn build_target(name: &str) {
    *held(&BUILD_TARGET) = name.to_text();
}

/// What [`build_target`] last set.
pub fn build_target_name() -> String {
    held(&BUILD_TARGET).clone()
}

/// `[build] environment = "untrusted"`, or `--environment=untrusted`
/// (ADR-397 D4).
pub fn environment_untrusted(untrusted: bool) {
    ENVIRONMENT_UNTRUSTED.store(untrusted, Relaxed);
}

/// Whether this build's environment is untrusted (ADR-397 D4): the emitter
/// leaves out the stop of a privileged start then (D3).
pub fn environment_is_untrusted() -> bool {
    ENVIRONMENT_UNTRUSTED.load(Relaxed)
}

/// `raw-sinks = "warn"`, the default, or `--raw-sinks=warn`
/// (ADR-raw-sinks-1 D3, D7).
pub fn raw_sinks_warn(warn: bool) {
    RAW_SINKS_WARN.store(warn, Relaxed);
}

/// Whether this build is at `raw-sinks = "warn"` (ADR-raw-sinks-1 D7).
pub fn raw_sinks_are_warn() -> bool {
    RAW_SINKS_WARN.load(Relaxed)
}
