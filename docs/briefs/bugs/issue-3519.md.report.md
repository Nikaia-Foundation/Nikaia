Result: done
Files: crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/open_collected_walk.nika tests/compiler/tests/open_collected_walk.stdout
Commit: A list collected from a walk of an open number holds that number, so a walk of it copies its items
Body: Traced cause (check_numbers4.nika, `open_list_of` / `open_items_of`): `collect()` of a walk of an open number (a literal range) gave `Vec[OpenInteger]` whose number the checker stopped tracking, so neither an in-place `.collect().iter()`/`.par_iter()` nor `let xs = (0..9).collect(); xs.iter()` found the walk's open number, `copied_walks` was never set and no `.copied()` was emitted: rustc refused `.map(fn(n) { slow(n) })` and `.map(slow)` (NK1343), and also plain `.iter()`, not only `par_iter`. New `open_collected` makes such a collect (no args, no type arguments) a list of the walk's number, read by `open_list_of` (so a `let` records it) and by `open_items_of` (in place). ADR-285 D34: a list of an open number's walk copies its items, as `[1, 2].iter()` already did. `nikaia fmt` also re-indented 4 lines of an unrelated block of the same file (whitespace only).
Fixes: #3519
Pushed: local 5467ff542815ff75bb6af81cdcb45b50c897090e
Tests: new open_collected_walk (both settings) green, failed on $NIKAIA_OLD with NK1343; `--filter open` 36 ok, `--filter collect` 33 ok, `--filter par` 537 ok; clippy nikaia-compiler clean; lower-std fixpoint stable; pre-push green incl. expectations (929)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a list collected from an untyped range (`(0..n).collect()`) can be walked with `iter()` or `par_iter()` and its items handed to a function taking a number, in place or through a `let`.
Issue: wrong I7: the cause was not the par_iter receiver emission in emit_core_calls.nika but the checker losing the open number at `collect()` (check_numbers4.nika `open_list_of`/`open_items_of`), and plain `.iter()` failed the same way; the expected 4999950000 was wrong for `0..100000`, which includes 100000 (5000050000)
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 447M, disk 51G free, no new entries over 100 MB)
Reviewed: 0b6f4433670b4671a9d3bfc317487e88f459fc31cf60106aa0e11cdf086df76f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
