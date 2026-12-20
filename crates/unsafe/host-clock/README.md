# host-clock

On `wasm32-unknown`, the host's two clocks, each through one import:
`env.nikaia_monotonic()` (`performance.now()`) and `env.nikaia_wall()`
(`Date.now()`), both milliseconds as an `f64`. On every other target the
crate is empty. `no_std`.

Its third import, `env.nikaia_timer(id, millis)`, is the runtime's wait on
this target (#4292, ADR-284 D25): where a native executor parks until its
nearest timer, `nikaia-std`'s `rt::hosted` asks the host for a timer and
returns; the `.js` answers with `setTimeout` and the export
`<prefix>_wake(id)`. Only a library with a pausing entry point imports it.

The target has no clock Rust knows: `std::time::Instant::now()` and
`SystemTime::now()` panic there, which traps the module (ADR-284 D35). So on
`wasm32-unknown`, `nikaia-std`'s `time::Instant` is its own type,
`HostInstant` in `crates/nikaia-std/src/time.nika`, over `monotonic`, and
`time::since_epoch` reads `wall` (#4291, ADR-platform-layer-v1). The
generated `.js` loader supplies both imports in `load` always; the imports
are plain, with no `#[no_mangle]` export behind them, so the linker keeps one
only in a module whose code reads that clock, and a library that reads no
clock imports neither.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `monotonic` | a call of the import `nikaia_monotonic()` | it takes nothing, touches no memory of the module and returns a number |
| `wall` | a call of the import `nikaia_wall()` | as `monotonic` |
| `timer` | a call of the import `nikaia_timer(id, millis)` | it takes two numbers, touches no memory of the module and returns nothing |

## Checks

The crate holds code only on `wasm32-unknown`, where neither the tests nor
Miri run; `scripts/check-unsafe-crates.sh` checks that it builds and lints
clean on the host. The imports are exercised by
`tests/compiler/tests/wasm_library_reads_the_clock.nika`, which builds a
library for the target and runs it under node.
