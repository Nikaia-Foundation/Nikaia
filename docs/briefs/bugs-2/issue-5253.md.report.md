Result: done
Files: scripts/drive.nika docs/warnings.baseline tests/compiler/tests/drive_relower.nika tests/compiler/tests/drive_relower.stdout
Commit: Driver: a merge's third attempt builds their emitter with both sides' std declarations
Body: The compiler of MERGE_HEAD is built from its tree with the merged index's crates/nikaia-std/std.contracts in place of its own (drive_tree_with_staged, through an index of its own). Where that does not build, or its first lowering fails for any reason (a refusal of the merged file is not told apart from another failure, which costs one more build of their compiler before the escalation), the log prints why and the attempt goes on with MERGE_HEAD's compiler as before. A merge whose std.contracts is theirs already builds theirs directly, as before. drive_repin also checks the pin's path with drive_operand, as drive_pin_tests does: drive.nika had 16 NK1308 against a census of 13 on HEAD, now 10. A first commit fixes a compiler defect met on the way (text_tiers.nika, flow_args).
Fixes: #5253
Tests: drive_relower with three new cases (their emitter and our declaration; merged declarations refused; merged declarations unbuilt), the older cases' output unchanged; drive_pin; a_name_of_either_kind_is_lent_to_a_parameter_handed_back_and_read_again (failed on $NIKAIA_OLD with five NK2105); 336 text and driver tests in both settings; pre-push all green but warnings (red on HEAD too, green after the drive_repin fix, rerun alone); unproved current; clippy clean. The three driver cases use stub BUILD, LOWER and cargo; no merge was run with real compilers.
Gate: green
Deviation: none
Found: A call or a name of either kind of text as an item of a list that must own its text is NK1343 instead of being converted or refused; no decision yet. Probe, whole file: `use std::process` / `fn pick(word: String, n: i64) -> String {` / `if n == 0 { return word }` / `return f"{n}"` / `}` / `fn main() throws {` / `println(process::command("echo", [pick("a", 0)]).run().stdout)` / `}`; `nikaia run` gives `error[NK1343]: Internal compiler error. Rustc output: mismatched types. Call Into::into on this expression to convert EitherText<'static> into nikaia_std::block::Text`. The same with `let xs = [pick("a", 0)]` then `process::command("echo", xs)`, and with `let x = pick("a", 0)` then `[x]`. `[pick("a", 0).clone()]` works and prints a. Expected: no NK1343, so either NK1102 naming `.clone()`, as a view in the same place gets (`[tree.trim()]`), or the made-owned conversion a value `if`'s arm in the same place gets (`.into()`, emit_core_leaves.nika note_owned_either_tails). suspected: emit_core_places.nika emit_core_list_lit emits each item without that conversion (settled by reading the lowered `vec![..]`).
Needs: none
Changelog: The driver finishes a merge where develop fixed the emitter and the lane declared a new std function: the third attempt's compiler has their emitter and both sides' `std.contracts`.
Issue: complete
Friction: one call added to scripts/drive.nika drew NK2105 at six unrelated lines, found only by bisecting; scripts/drive.nika was over the warnings census on HEAD, so any commit touching it was red.
Disk freed: none; target/nikaia-project-tests 3.4G, / 14G free, new entries over 100 MB: none
Reviewed: 41b2c8464b486adc934da8f82d11e1eb7c6e3371e5a7cba44c2b3c51b22b64bc
Pushed: local 016019c991d089b0fb8fe9b8b4ce47397a2a3e3b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
