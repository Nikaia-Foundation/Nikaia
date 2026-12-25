Result: done
Files: crates/nikaia-std/src/compiler/check_collect_reread.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_collect_reread.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_list_collected_only_to_compare_with_ascii_is_warned.nika tests/compiler/tests/a_list_collected_only_to_compare_with_ascii_is_warned.stderr tests/compiler/tests/a_list_collected_only_to_walk_once_is_warned.nika tests/compiler/tests/a_list_collected_only_to_walk_once_is_warned.stderr tests/compiler/tests/a_list_collected_and_used_otherwise_is_not_warned_as_reread.nika tests/compiler/tests/a_list_collected_and_used_otherwise_is_not_warned_as_reread.stdout tests/compiler/tests/fix_walks_the_sequence_for_a_list_walked_once.nika tests/compiler/tests/fix_walks_the_sequence_for_a_list_walked_once.stdout
Commit: checker: NK1372 warns on a list collected only to be read again as its sequence offers
Body: New pass check_collect_reread.nika, asked at the end of each block beside NK1385, on `let v = SEQ.collect()` of a std sequence into a list (flow.listed_collects). (a) v walked by one `for` at the let's level: help `for c in SEQ`, nikaia fix rewrites the for and deletes the let. (b) v only counted and read once per turn of one `while i < v.len()` whose body ends in `i += 1`, i from 0: help `for c in SEQ`. (c) v = s.scalars of a text, every read only compared with an ASCII char literal (directly or through `let c = v[i]`): help `s.bytes[i]` / `s.bytes.len()` (ADR-320 D11); every index is a block-level `let mut` started and reset only at 0, within a `starts_with` of an ASCII literal it stands under, or at a parameter of a non-public top-level function whose every caller in the package (world.beside) hands 0 or such a value for the same text. Silent when v is changed, kept, handed on or back, an item is handed on or pushed, read at `v[i+1]`, or the start is under a non-ASCII prefix or a caller does not answer. The probe of the issue warns (c).
Fixes: #1932
Tests: target/fast/nikaia test --both-settings --project tests/compiler --filter a_list_collected (3 ok) and --filter fix_walks_the_sequence (1 ok); the two warned tests and the fix test FAILED on the old compiler $NIKAIA_OLD (b78aa57ed7aa); no NK1372 in any other tests/compiler program with a let-collect, in std (lower-std) or in packages/yaml and packages/logic (nikaia check src/main.nika, both Checked)
Gate: green
Deviation: Done when's "yaml package checks hold" was checked as nikaia check of packages/yaml (no NK1372): its digits_in/is_int/is_float/fold already read s.bytes (2e9dcae6a, 809131b6d), so the old collect shapes are kept as test copies in a_list_collected_only_to_compare_with_ascii_is_warned.nika; the caller check of case (c) does not read grammar actions, and case (a) asks a chain of a name, fields and calls without arguments (a chain with arguments, a lambda among them, is left silent)
Found: none
Needs: none
Changelog: NK1372 warns on a list collected only to be walked once, read once front to back, or (of `s.scalars`) only compared with ASCII characters; `nikaia fix` rewrites the walk-once case to walk the sequence.
Issue: complete
Owner: none
Comment: none
Friction: the background build-wait loop (`while pgrep ...`) hit the 600 s foreground limit once and ran on in the background
Disk freed: DISK
Pushed: local d553bc04d9defb9b7a5fc7c13814df602a4e11ab
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-08: auto-accepted (Result/Deviation as written)
