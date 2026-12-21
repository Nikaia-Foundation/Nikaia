1. **Most time:** CBMC runs. The before run took about 15 min, the after runs ran out of memory or hit the 25-min timeout, and one run built half before and half after my edit, so I had to run it again.
2. **Looked up:** how the earlier run (#4475) built its harness (a scratch crate with nikaia-std by path), where `Gate`, `Waiting`, `Rest` and `Adaptive` are exported (`std::task` via `tasks.rs` `#[path]`), and that `ask_again` reaches `rt::timer` (Instant-only). The brief could have handed me the harness itself.
3. **Checks:** before and after harness (both needed), clippy, fmt, pre-push, eight gate tests (needed). Wasted: the first kani run, which compiled while I edited, and the unwind-2 run, which gave no verdict.
4. **One change:** a kani issue should carry its harness as a file-ready snippet, with its `Cargo.toml` and the CBMC limits (`ulimit -v`, unwind, timeout). Builders should also run harnesses against a `git archive` copy, never the live tree.
5. **The issue:**
   - `broke I5`: the probe was prose ("+ polled"), not a whole harness with its manifest and command.
   - `rules-gap`: the decision didn't say how the gate's `wake_at` (which needs an Instant) should behave under kani.
   - `knowledge: Kani | kani::any() can be used inside a dependency crate (nikaia-std) under cfg(kani); cargo kani makes the kani crate available there.`
6. Facts:
   - `Fact: Kani | a cargo kani harness over the live checkout recompiles nikaia-std mid-edit; run it against a git archive HEAD copy, or don't edit during the run.`
   - `Fact: Kani | grep the kani log for "VERIFICATION|Failed Checks|CBMC failed"; a filter on "error" is swamped by future-incompat warnings.`
7. Facts:
   - `Fact: Kani | key files for the clock: crates/nikaia-std/src/rt/mod.rs (Moment, now, wake_at) and task/gate.rs; the sleep and deadline clocks (group.rs, moved.rs, tasks.rs Deadline, par.rs) are still Instant.`
   - `Fact: Kani | 2026-12-21, commit 28c6215b: the Waiting::during harness has no clock_gettime failure left; at unwind(4) CBMC hits Out of memory (ulimit -v 7812500), at unwind(2) no verdict in 1500 s, stuck in core::slice::sort over u64.`
