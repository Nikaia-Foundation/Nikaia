1. **Most cost:** two full `lower-std` cycles, about 10+ minutes each because prover files changed. The first one only showed that `through_loops=false` proved too few indices. On top of that, a whole-file `check --bounds fix.nika` ran more than 10 minutes and I killed it.
2. **Looked up:** ADR-prover-loops-v1 D14 (every build asks checks through loops, so the filter must pass `through_loops=true`). Also the `bounds::proven` signature and its `node_key` keys, how `unwritten_call` decides taint, and the issue's own text after the summary (I read it back from the transcript).
3. **Checks run:**
   - Useful: the p1, p2, inside and proved probes; p3/p4/p5 to locate p2's taint behaviour; the small `match`-versus-`if` guard probe.
   - Wasted: the first cycle with `through_loops=false`, and the whole-file `check --bounds` of fix.nika and project_tests.nika.
4. **One change:** the brief should say "before building, run `check --bounds` on each std site the decision relies on, cut down to its function". That would have shown in minutes that the bounds walk proves only 9 of the 15.
5. **What the issue lacked:**
   - `wrong I7`: the Decision assumes `bounds::proven` proves all 15 std sites. It leaves six unproved: fix.nika:176 and :281, modules.nika:430, project_tests.nika:833, 1119 and 1123.
   - `broke I5`: "the 15 std sites" are not listed, only 4 named; the probe should be the list of sites with their lines.
   - `rules-gap`: for p2, nothing ruled out whether a list's `.len()` counts as outside data at a call. That is a language decision, not a defect.
6. **Traps:**
   - Fact: Ledger and bounds proofs | A filter that asks `bounds::proven` for the checker must pass `through_loops = true` (ADR-prover-loops-v1 D14); with `false` most loop indices come back unproved.
   - Fact: Ledger and bounds proofs | The bounds walk takes an `if` guard but not a `match` on the same bool, so `match at < xs.len() { true => xs[at] ... }` stays checked.
   - Fact: Core | `rm` with a glob in `tests/compiler/tests/` can hit tracked tests; delete your new files by full name.
7. **Work area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | Key files: prove_run.nika (`prove_rounds`, where a post-pass filter goes), prover_state.nika `unstatable_call` / `unwritten_call` (taint at the call), crates/nikaia/src/check/host.rs `proved()` (where bounds facts reach the prover).
   - Fact: Ledger and bounds proofs | 2026-12-13, wip/issue-1628-run4 82328cf: with bounds-proved indices kept, `lower-std` still refuses 6 std indices, NK1302 at calls fix.nika:86 and :97, modules.nika:1336, project_tests.nika:809, :2044 and :2130.
   - Fact: Ledger and bounds proofs | Probe a std site by copying its function into a scratch file with a `main` that feeds it `io::read_to_string()`; a whole-file `check --bounds` of fix.nika takes over 10 minutes (2026-12-13, HEAD 519184fc).
