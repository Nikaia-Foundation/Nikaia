Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/check_program.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/check_program.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_grown_view_is_copied.nika tests/compiler/tests/a_grown_view_is_copied.stdout tests/compiler/tests/a_grown_lent_view_is_refused.nika tests/compiler/tests/a_grown_lent_view_is_refused.stderr
Commit: A view a let mut grows is copied into text of its own (#3135)
Body: The checker and the tier pass only knew grown literals and grown cuts. A plain view bound by `let mut` and grown (`+=`, `s = s + x`, an f-string, push_str) was emitted as `let mut s = w;` with `w: &str`, and rustc refused it (NK1343/NK1105). Now: the checker's new branch (check_core_stmt_copied_view) records the fact `grown_views`; emit_stmt_let writes `GivenText::given_whole(value)`; text_tiers makes the local owned text. Growth counts here only when it is text-only (new `grown_only_text_of`: `+`, f-string, push_str/insert_str/make_ascii_*), because the broad grown set also holds collections grown by push/insert. Views of map slots (#1388) and `&mut` views are left alone. A view of a lent source (a `for` over a parameter's list) draws NK2106 with the `.clone()`/`keep` help, as a grown cut already does (D33).
Fixes: #3135
Pushed: local 340558b46d48600cb4ee8069fab922ba64212691
Tests: a_grown_view_is_copied and a_grown_lent_view_is_refused pass at --both-settings, and both FAILED on $NIKAIA_OLD (NK1343 `+=` on str, NK1105); filters text 277, given 46, grow 20, view 345, slot 5, mut_ 118, cut 40 all ok at --both-settings; lower-std fixpoint reached; cargo fmt clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `let mut` bound to a view of text and then grown (`s += x`, `s = s + x`, `s = f"..."`, `push_str`) is now copied into text of its own, where rustc used to refuse it; a view of a borrowed source draws NK2106 with a `.clone()` help (ADR-text-representation-v2 D32, D33).
Issue: complete
Owner: none
Comment: none
Friction: CheckFacts already has a field `copied_views` (ADR-387 D1), and reusing the name cost a cycle on NK1172; growth by `push`/`insert` also marks lists and sets as grown, which a first tier change tripped over in std (NK1102 on BTreeSet[String] items)
Disk freed: none; cache target/nikaia-project-tests 2.4G, disk 6.9G free of 252G (83% used), no new cache entry over 100 MB
Reviewed: 5f16f4be2dbbeece988402f6fcaf71709e74cd07cced9a4f77d9e7d920ac11d8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
