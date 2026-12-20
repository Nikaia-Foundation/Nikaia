1. **What cost the most:** waiting on builds and runs, not turns. The old binary's first `lower-std` took 3m50s and then stopped on a `text` I had missed in my sed edit, which cost one extra round. After that came the full cycle and a second build plus `lower-std` for the fixpoint check. Only about 25 turns in total.
2. **What I looked up:** that `EmitOut` exists and where it is defined (`emit_out.nika`). I also looked up the expected stderr format (`file:line: a task stopped: …`, from `abort.rs` and an existing `.stderr`). The issue already named `emit_core_args.nika` and the dropped `entries`, which saved most of the search.
3. **Checks:**
   - Run: the issue probe on old and new binaries, a probe matrix of 4 shapes, the new test before and after the fix, 7 filtered test groups, the fixpoint, fmt, clippy and pre-push.
   - Wasted: the separate fixpoint rebuild. The lowered text could not change, because the fix only moves map entries and writes no different Rust.
4. **One change:** the cycle line in builder.md could add "a change that touches only source-map or comment output needs no fixpoint build". Saving about 5 minutes per run.
5. **What the issue lacked:**
   - `rules-gap`: it named only the lambda shape. The same cause also broke closure tasks and tasks inside `async {}`, and a "check the sibling emitter paths" hint would have helped. I found them by probing anyway.
   - `knowledge: Lowering and lower-std | emit_core_args.nika's task and group emitters wrap the body text many times (fell, bound, started, gate), and each wrap must keep EmitOut.entries or the abort table loses those lines.`
6. Traps for the next builder:
   - `Fact: Lowering and lower-std | Wrapping an EmitOut by re-pushing body.buf into a fresh EmitOut drops its map entries; use EmitOut::push_around (or append) so the abort table keeps the .nika lines.`
   - `Fact: Probes | Whether a panic site is mapped shows in the generated __NIKAIA_PLACES table at the end of the file `nikaia lower main.nika` writes: a Rust line missing there prints as main.rs:N.`
7. `Fact: none`
