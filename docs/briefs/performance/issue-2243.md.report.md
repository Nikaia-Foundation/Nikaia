Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_walked.nika crates/nikaia-std/src/compiler/emit_contracts.nika crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/view_changes.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_walked.rs crates/nikaia-std/src/compiler/lowered/emit_contracts.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia/src/check/host.rs crates/nikaia/src/contracts/keep.rs crates/nikaia/src/view_changes.rs tests/compiler/tests/a_changed_cut_while_another_cut_is_read_is_refused.nika tests/compiler/tests/a_changed_cut_while_another_cut_is_read_is_refused.stderr tests/compiler/tests/a_move_while_a_cut_is_read_lends_the_text.nika tests/compiler/tests/a_move_while_a_cut_is_read_lends_the_text.stdout
Commit: A cut read after its source moves lends the text, a changed cut beside a live view is refused (NK2305)
Body: text_tiers late_sources counts a range cut as a view of its base (ADR-293 D23), so a move while the cut is read lends a view (ADR-views-3 D8, D9); the checker records given cuts (facts.cut_gives) and vc_let refuses one while another view of the source is read later (NK2305, ADR-text-reuse-1 D2); Rust added: one parameter threaded through view_changes.rs analyse (plus allow too_many_arguments), check/host.rs view_change_findings, contracts/keep.rs
Fixes: #2243
Pushed: local 2e883fe94700e0ac2d5a95ff7fee565e77126a62
Tests: new a_move_while_a_cut_is_read_lends_the_text and a_changed_cut_while_another_cut_is_read_is_refused green --both-settings, both failed on the unfixed binary (NK1343); 14 related cut/give/field tests green --both-settings; lower-std fixpoint clean; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: `fn moved(keep line: String) -> String { let m = line.find(";") ?? return line; return f"{m}" }` gives NK1334 "`line` is marked `keep`, but `moved` never keeps it" plus NK1104 at `return line` today (target/fast/nikaia run, HEAD build); it should compile as the `if line.len() == 0 { return line }` form does (ADR-views-3 D2: a returned keep parameter is kept); traced: keeps.nika keeps_expression arm `Expr::Return(value, _) => keeps_maybe(...)` never calls hand_over_maybe, which Stmt::Return does when !context.returns_a_view; the trim twin `let t = line.trim()` before the same `?? return line` fails alike
Needs: none
Changelog: Moving a text while a cut of it is still read no longer fails with an internal error (NK1343): the moved place gets a view, and a cut that is changed while another view of its source is read is refused with NK2305.
Issue: wrong I7: the suspected check_takes.nika hands_over_path_of was not the cause; the late-read walk in text_tiers.nika late_sources did not see a cut as a view, and view_changes.nika vc_let did not check a given cut against live views
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.9G kept, disk 14G free of 252G, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 5f715143d2888ff5760c9addee2e6989f7b0ab7643075e5ed0ea2b4b8d604317
