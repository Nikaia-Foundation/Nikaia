# ADR-host-primitives-v1: Build-time constants, a worker stack size and a child's process group

**Status:** Accepted
**Date:** 2026-12-20
**Answers:** Three forms the block moves of `crates/nikaia` need and Nikaia
lacks. Met in the first run of "Platform primitives for the crates/nikaia
block moves" (#4181): m1 (a value fixed when Cargo builds the crate), m2 (a
parallel walk whose workers need a deep stack) and m3 (a child spawned in its
own process group, killed with it).
**Supersedes / Related:**
* [ADR-platform-layer-v1](adr-platform-layer-v1.md) D2, D5: a platform call
  plus its error mapping is Rust; the host hands values through.
* [ADR-async-v7](adr-async-v7.md) D27: `limit:` is the parallel walk's thread
  count; D2 here adds its stack size beside it.
* [ADR-exit-v1](adr-exit-v1.md) D8: `process::exit` already ends `main` with a code, so
  m5 needs nothing.

## 1. Question

`comptime` runs during `lower-std`, not when Cargo builds the crate, and
cannot read the environment (`NK1152`); so `NIKAIA_HOST_TRIPLE` and
`NIKAIA_RUSTC_VERSION`, which `build.rs` sets, are out of reach. The
lowering's parallel walk (`sysroot.rs` `in_parallel`) gives each worker a
256 MiB stack, which `par_iter(limit:)` cannot say. `process::run(within:)`
spawns in its own group, `process::spawn` cannot.

## 2. Decision

### D1 — A build-time constant is handed through by the host

A value `build.rs` fixes is read by a Rust accessor of the crate that builds
it (`env!` / `option_env!` inside), described in that crate's
`crate.contracts`, one function per value (ADR-platform-layer-v1 D5). The
language gets no build-time environment read: `comptime` stays free of the
environment, and the accessor is the one place the value enters.

### D2 — `stack_bytes:` beside `limit:` on the parallel walk

The parallel walk takes `stack_bytes: i64` as a named option beside `limit:`
(default: the pool's own). A value below 64 KiB panics where the options are
made, as `limit:` below 1 does. No new `par_map`: the walk already keeps order
(`Order`) and its count.

### D3 — `process::spawn(group: true)`; `kill` ends the group

`process::spawn` takes `group: bool = false`. With `true` the child starts in
its own process group, as `run(within:)` already does, and `Child::kill` ends
the whole group; on a platform without process groups `group:` is accepted
and `kill` ends the child. `Child::wait_timeout(d: Duration) -> i32?` waits at
most `d` and gives the exit code, or `null` when it is still running. Existing
calls are unchanged, since the option has a default.

## 3. Consequences

#4181 builds D1-D3. m4 (subcommands) is ADR-cli-v1 D9-D12, built by
"`Command[f, g]`: `main` picks a function by the first word" (#2640) and
"Shared options of `main` and command help" (#2641), not by #4181.

Built by #4181 (D1-D3).

## 4. What this does not decide

Whether `comptime` may ever read a build input; nothing here needs it.
