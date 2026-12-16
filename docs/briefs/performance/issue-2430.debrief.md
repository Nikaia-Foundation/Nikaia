1. **What cost the most:** the callgrind run took 4 h 30 min of wall time. It outlived three 2-hour background waits and one session interruption, and only survived because it was started with `setsid nohup`. A second cost was `callgrind_annotate`: given several dump files it silently reads only the first, so my first sums were wrong.
2. **What I looked up that the brief could have handed me:** what "warm" means and how to get it (a fresh `NIKAIA_LOWER_CACHE_SALT` on a `git archive` copy, books kept). Also the symbols for each category (`proofs_read`, `proofs_solve`, `proofs_search::{closure#0}` for the async body, `lg_verify`), and that `~/.cache/nikaia/proofs` answers searches outside CI.
3. **Checks run, and which were wasted:**
   - The native timed run with `NIKAIA_LOWER_TIMES` and the gdb stack samples were useful: they showed the bounds walk dominating before callgrind could.
   - The first multi-file `callgrind_annotate` sums were wasted.
   - The extra interim dump (dump 3) was harmless.
4. **One change that would have saved the most:** a line in builder.md or `docs/measuring.md` saying that a whole `lower-std` under callgrind takes about 4.5 h. It should say to start it with `setsid`, dump at each `lower-std~ ... ended` line and annotate each dump on its own.
5. **What the issue lacked:**
   - `rules-gap`: "a warm lower-std" was not defined; with no salt it lowers nothing and costs 1.3 G.
   - `knowledge: Measuring | the four parts map to proofs_read (verification), proofs_solve/sv_ask (search), self of winnow*/lasso/nikaia::parser, and glibc malloc plus __rust_alloc*.`
   - `rules-gap`: the issue gave no hint that the bounds prover, not proofs, dominates. A gdb sample would have shown it at once.
6. Traps the next builder will meet:
   - Fact: Measuring | `callgrind_annotate` given several dump files reads only the first; annotate each `callgrind_control -d` dump on its own and sum them.
   - Fact: Measuring | A whole salted `lower-std` under callgrind takes about 4.5 h, longer than the 2 h background limit; start it with `setsid nohup` and wait in repeated chunks.
   - Fact: Measuring | An `async fn` of the lowered compiler shows in callgrind as `NAME::{closure#0}` (e.g. `proofs_search::{closure#0}`), not as `NAME`.
7. For the next builder in the measuring area:
   - Fact: Measuring | 2026-12-07, develop 15ac636e0: a warm `lower-std` (fresh salt, books present) is 3,112.7 G Ir. The bounds prover is 59.6 % of it, `packages/logic`'s ledger panics pass alone 44.5 %, the check walk 10.7 %, verification 1.1 %, search 0, parser 1.3 %, allocator 8.6 %.
   - Fact: Measuring | A quick look at where a native `lower-std` spends its time comes from `gdb -p PID -batch -ex 'thread apply all bt 40'` taken about 20 times: on 2026-12-07 at 15ac636e0, 19 of 20 samples were in `bounding_*` under `bp_pre_walks` during the logic package's panics phase.
   - Fact: Ledger and bounds proofs | 2026-12-07, develop 15ac636e0, native: the logic package's `ledger panics` phase takes 125–157 s of a 4 min 36 s salted `lower-std`. That is the largest single target for #727.
