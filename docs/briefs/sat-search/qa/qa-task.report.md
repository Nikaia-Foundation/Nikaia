Result: partial, then `drive_check_mark` passes alone but has little margin under its 300 s limit and may go red again when the driver runs it beside other steps
Tests: `unproved.nika --check` current; `range_spelling` 6 passed; `drive_check_branch`, `drive_check_turn` and `a_check_asks_a_question_a_value_had_refuted` passed at both settings (before the `WALK_VERSION` raise); `drive_check_mark` at both settings timed out at 300 s in one setting on the first run, passed at one setting in 174 s, then passed at both in 423 s; `pre-push` green with `expectations` (1417 tests) and the `bounds_`/`prover_` area tests; clippy ran before the version raise; the whole of `cargo test --test it` and `ledgers --check` not rerun
Gate: green
Deviation: took develop's driver speed-up (7a33897c22) into the lane as its own commit, because `drive_check_mark` ran out of time without it; raised `WALK_VERSION` from 100.0 to 100.1 because `walk-version` requires it for any change to a walk file
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: repeated runs of `drive_check_mark` (3 to 9 minutes each) to tell a slow machine from a slow change
Pushed: local 01178a074f2404e97585c0f6c96a545a443e9054
Commit: The driver's check runs a script kept under its content, and waits no longer than it must (develop's 7a33897c22, taken over: drive_check_mark ran out of its 300 s)
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_check_asks_a_question_a_value_had_refuted.nika scripts/drive.nika tests/compiler/tests/drive_check_branch.nika tests/compiler/tests/drive_check_mark.nika

> All three red checks now pass here, fixed in three local commits (nothing pushed). `drive_check_mark` has little time to spare, though, and could time out again on a busy machine.
> 
> **What was broken and how it's fixed**
> - **`unproved`** (one more overflow in `bounds_walk.nika`), from the commit "A walk puts a check's question even where earlier values had refuted it": its new `value + 3` is now `value | 3`. The result is identical, because the two low bits are zero there, and there is nothing to overflow. `walk-version` then required a version raise, so I took `WALK_VERSION` from 100.0 to 100.1 (kept walks still hold). The commit also carries the regenerated `lowered/` files and the compiler's proof book (`00808e1873`).
> - **`range_spelling`**, from the same commit's new test: its `for length in root + 1..15` means to include 15, so it now carries the `// the end included` marker (`c8e1d67af8`).
> - **`drive_check_mark`** (timed out at 300 s): `develop` already has a speed-up for it, `7a33897c22`, which this lane didn't have. I applied that change unaltered as its own commit (`01178a074f`).
> 
> **Checks run**
> - `unproved --check` is current.
> - `range_spelling`, `drive_check_mark`, `drive_check_branch`, `drive_check_turn` and the new walk test pass. The driver tests ran before the version raise.
> - `pre-push` is green, including `expectations` (1417 tests) and the `bounds_` and `prover_` area tests.
> - Clippy ran before the one-line version raise.
> - I did not rerun all of `cargo test --test it` or the ledger check.
> 
> **The remaining risk: `drive_check_mark`**
> - One run takes about 174 s on this machine when idle, and the limit is 300 s per setting. It took 237 s before the speed-up.
> - At both settings it passed with warm caches (423 s in total). The one earlier attempt, right after the change, hit 300 s in one setting.
> - The driver runs it beside other heavy steps, so it may go red again. The machine runs these driver tests about 2× slower than the figures in `develop`'s commit message. I didn't find where the waiting time goes, and I didn't raise the limit.
