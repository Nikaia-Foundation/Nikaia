1. **Most time:** five build cycles of about 4 to 15 minutes each, on a machine shared with the driver's check tree. One was lost to a rustc error in my own lowered code (a `for` over an owned list at its last use, the known defect #5284). I also ran the whole probe matrix twice on the old binary, once after that failed build and once while a build was still running.
2. **Looked up:** where a new `VcAsk` field is wired (`check_walked`, `emit_contracts`, `view_changes.rs`, `check/host.rs`, `ledger_columns.nika`), how `walk.hoisted_args` lives through a nested call, and which ADR takes the decision (ADR-views-v5, new D38).
3. **Checks:** `lower-std` fixpoint, fmt, clippy, unproved, warnings, specification drift, pre-push with `expectations` (1260), and `nikaia test` on 500 and 897 programs. Wasted: the two stale matrix runs, a `warnings` run that hit the 600 s limit, a truncated clippy run I repeated, and one test failure from editing its expectation mid-run.
4. **One change:** the cycle command in `builder.md` should stop at the first failed build and print `BINARY STALE`, so no probe matrix runs on the old binary.
5. **Issue lacked:**
   - `rules-gap`: the decision covered a named value only, not the same statement, a `for`, a `match` arm, or a chained `.or_insert([]).push(t.len())`.
   - `rules-gap`: it asked for `NK2305` on an argument that views the map, without saying how that sits beside `NK1102`, which text now gets too.
   - `knowledge: Lowering and lower-std | A call written in a receiver clears walk.hoisted_args, so emit_core_receiver saves and restores it.`
6. **Traps:**
   - `Fact: Lowering and lower-std | After a cycle, check that the build step printed no error and that target/fast/nikaia is newer than the lowered files before running any probe.`
   - `Fact: Checker and views | A new VcAsk field is also added in check_walked.nika, emit_contracts.nika, ledger_columns.nika, view_changes.rs and check/host.rs.`
   - `Fact: Checker and views | What an arm binds must be passed to vc_block_from as a seed, since the uses of outer views are not asked again inside a block that does not return.`
7. **Same area:**
   - `Fact: Checker and views | Map entries held in use are decided in view_changes.nika (vc_entry_view, vc_entry_beside, vc_entry_reads) from the checker's entry_views, and the argument is bound ahead through emit_place_lent (07775b5ac7, 2026-12-26).`
   - `Fact: Checker and views | nikaia test --both-settings with the filters entry, or_insert, _map, mutable and _view_ runs 500 programs (07775b5ac7, 2026-12-26).`
