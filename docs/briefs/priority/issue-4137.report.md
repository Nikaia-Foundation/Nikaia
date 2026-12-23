Result: done
Files: crates/nikaia-compiler/src/check_types.nika crates/nikaia-compiler/src/lowered/check_types.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_for_over_an_array_parameter_pushes_its_bytes.nika tests/compiler/tests/a_for_over_an_array_parameter_pushes_its_bytes.stdout tests/compiler/tests/a_for_over_an_array_parameter_binds_each_element.nika tests/compiler/tests/a_for_over_an_array_parameter_binds_each_element.stdout
Commit: compiler: a for over a plain Array[T] parameter binds T, read out of the view where it copies
Body: element_walked gave Unknown for a run written without ref (ADR-views-v5 D11 makes `xs: Array[T]` a run either way), so the checker accepted anything of the element and marked no copy; the lent walk's `&u8` reached rustc as NK1343 at `out.push(b)`. Reported by Ace of Silicon Scaffolding.
Fixes: #4137
Changelog: A `for` over a plain `Array[T]` parameter binds `T`, as one over `ref Array[T]` or a local view does: `for b in more { out.push(b) }` over `more: Array[u8]` builds, a number or a `bool` is read out of the view, a `String` stays a view of it (ADR-views-v5 D11, #4137).
Tests: a_for_over_an_array_parameter_pushes_its_bytes and a_for_over_an_array_parameter_binds_each_element pass --both-settings, failed on the old binary (NK1343, 5 sites); --filter array 20/20, slice 8/8; view 420/423 and run_ 48/49 with the 4 failures (a_keep_in_a_public_function_with_a_view_counts_atomically, a_keep_whose_views_stay_on_one_thread_counts_plainly, migrate_views3_bytes_comptime, run_builds_a_loose_file_once_under_each_spelling) failing the same on the old binary; lower-std fixpoint holds; clippy clean
Gate: green
Deviation: none
Found: the prover refuses an index read after a call in the same expression that grew the list: `fn fill(mut out: Vec[i64]) -> i64 { out.push(7) out.push(8) 2 }` then `let mut kept: Vec[i64] = []` and `let s = fill(kept) + kept[1]` (also `println(f"{fill(kept)} {kept[1]}")`) draw NK1207 "`kept[1]` is out of bounds every time it is reached ... `kept.len()` is 0" on HEAD's build, where `let n = fill(kept)` then `kept[1]` runs and prints 8; operands are evaluated left to right, so the read is in bounds; cause unknown (suspected: the bounds pass takes the facts of the statement's start for every operand, not after the earlier call's change of `kept`)
Needs: none
Issue: met I1-I13: program, output, versions and a working form given; its guess (iteration by reference) held for the lowered Rust, but the cause was the checker typing the element Unknown, not the emitter
Friction: none
Reviewed: a7865c0d96bb23350a36feefdb0f3e8c5d7c8e14bea4f705d67b33e5db402e09
Pushed: local 12390caa50a48769451c63ec6710f9d54adac792
Disk: target/nikaia-project-tests 740M, / 40G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
