1. **Most turns:** my first probe named its struct `Seen`, which collides with std's `Seen[T]`. Three turns went to telling that checker defect apart from a mistake in my probe, and after that the run went straight through.
2. **Looked up:** which Nikaia form reaches `queues_admitted` / `own_admits`. It is a one-task `async(admission: s)` inside a gated group, emitted by `emit_core_args.nika` around line 3381 as `start_paused_admitted` in `tasks.rs`. I also looked up that a std-only fix needs no compiler rebuild, because programs build against the working tree's std.
3. **Checks:** the probe on the working tree, then the fails-before run with `NIKAIA_SYSROOT` on a HEAD copy. After that, seven `--both-settings` filters, clippy, `cargo fmt` and pre-push. The wasted one was `cargo test -p nikaia-std --lib task::`, which matched 0 tests. Clippy was arguably wasted too, since it was a 20-line std change.
4. **Brief change:** for runtime issues (`crates/nikaia-std/src/task/*.rs`), say "no `lower-std` or compiler build needed; a program picks up std from the working tree". That rule saves a 10-minute cycle.
5. **What the issue lacked:**
   - `broke I4`: it gives no probe. Each path is reached only through a specific form (a gated group with a one-task `admission:` that withholds once), and a five-line snippet would have saved the search.
   - `rules-gap`: its Done when ("no path passes a fixed 0") ignores `asked` and `decide_program`, which honestly have no earlier time to measure from.
   - `knowledge: Core | A change only to crates/nikaia-std/src/*.rs is tested with no rebuild, and its fails-before run uses NIKAIA_SYSROOT on a git-archive copy of HEAD's crates, Cargo.toml and Cargo.lock.`
6. **Traps for the next builder:**
   - `Fact: Probes | A user type named like a std type (Seen) is taken for the std one, so name probe structs distinctly (Watcher, Recorder).`
   - `Fact: Probes | An update block that replaces its value without reading it is NK2207; write .set(v).`
7. **For the same work area:**
   - `Fact: Async runtime | A strategy's Load is built in crates/nikaia-std/src/task/gate.rs: GateState::load (the gate's own asks), Waiting::own_load (a task's own strategy, since 353939c0) and admission_first (detached tasks); asked and decide_program pass elapsed 0 on purpose.`
   - `Fact: Async runtime | queues_admitted is reached by async(admission: s) e inside async(limit: N) { … }, and own_admits by the same form with a strategy whose first decision has start 0 (test an_own_strategy_under_a_gate_sees_time_pass, 2026-12-13, 353939c0).`
