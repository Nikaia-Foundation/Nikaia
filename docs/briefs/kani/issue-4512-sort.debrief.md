1. **Most time:** each CBMC run took 13 to 24 minutes before it ran out of memory. About 12 bisect harnesses went to plain `cargo kani` before I found the field-sensitivity limit. One full run was lost when the session was cut off.
2. **Looked up:** the project's Kani command line (`project_drive_kani_field_limit` in `project_drive.nika`, field limit 1024). I also had to learn that `--harness` matches substrings, so `--exact` is needed. A harness crate also has to be inside the copy's workspace, because nikaia-std inherits workspace dependencies.
3. **Checks:**
   - Useful: the baseline, the no-op sort, the `t_gate`/`k_rc` probes with and without the 1024 limit, the sorted-insertion run, and the loop-unwinding counts.
   - Wasted: every plain `cargo kani` bisect (OOMs that came from the missing field limit), the `len > 1` guard run (the length is symbolic) and the `-Z restrict-vtable` run.
4. **Change that would have saved most:** give the brief the exact `cargo kani` command of the project's Kani mode, including `--exact` and `--max-field-sensitivity-array-size 1024`, plus a scratch harness-crate recipe.
5. **What the issue lacked:**
   - `wrong I7`: it names the sort as the cause, but the sort is only part of it. Without the field limit, Gate's vtable drop explodes first. With the limit, the futex mutex on `Woken.ids` is what remains.
   - `broke I5`: its probe command left out the Kani mode's CBMC args, so it reproduced a different explosion.
   - `knowledge: Core | CBMC treats a Vec taken from a Mutex in Arc<Woken> as having a symbolic length, so a length guard around the sort is still explored`.
6. Traps for the next builder:
   - `Fact: Core | cargo kani --harness matches substrings; use --exact with the module path, or several harnesses run in one 8 GB cap.`
   - `Fact: Core | A Kani harness outside the project's Kani mode needs --cbmc-args --max-field-sensitivity-array-size 1024, or the Rc/Arc vtable drops explode (Gate::new then drop: OOM at 128 s without it, SUCCESSFUL in 3 s with it).`
7. Kani-area facts, all from runs on 2026-12-21:
   - `Fact: Kani mode | Measure: cargo kani -p h --harness proofs::waiting_during --exact -Z unstable-options --cbmc-args --max-field-sensitivity-array-size 1024 under ulimit -v 7812500, in a scratch copy with a harness crate h in its workspace.`
   - `Fact: Kani mode | waiting_during, unwind 2, field limit 1024, on HEAD b355db775 with pump_due's sort replaced by binary_search+insert: OOM at 1359 s, symex unwinds std futex Mutex::lock_contended 86 times.`
   - `Fact: Kani mode | Same harness and limit, unchanged code at b355db775: OOM at 1280 s, the symex dominated by the slice sort.`
