Result: partial
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_option_element_of_a_lent_list_handed_back_is_refused.nika tests/compiler/tests/an_option_element_of_a_lent_list_handed_back_is_refused.stderr tests/compiler/tests/an_option_element_of_a_lent_list_that_copies_is_handed_back.nika tests/compiler/tests/an_option_element_of_a_lent_list_that_copies_is_handed_back.stdout tests/compiler/tests/known/a_text_option_of_a_lent_list_chosen_in_an_arm_is_copied.nika tests/compiler/tests/known/a_text_option_of_a_lent_list_chosen_in_an_arm_is_copied.stdout
Commit: An option element of a lent list handed back by value is refused with NK1131, not NK1343
Body: check_core_a_lent_place_given_away skipped every nullable element as a map read (NK1102's); a list's `v[j]` of type `T?` whose `T` neither copies nor is copied is now refused as any lent element is (`return v[0]`, `return if b { null } else { v[1] }` out of `ref Vec[String?]`); `Vec[i64?]` and a copy struct's option still copy out. The issue's own let+match probe stays as a known defect (stdout `a`, D13 copies text chosen in arms).
Part: #3741
Tests: new refusal test fails on the unfixed compiler (NK1343, run with target/bins/94039a32616a), both new tests pass --both-settings; known test still fails (NK1343); pre-push green incl. expectations (989 tests).
Gate: green
Deviation: none
Found: `fn pick(v: ref Vec[String?], j: i64, b: bool) -> String? { let n = match b { true => null, else => v[j], }; return n }` gives NK1343 "cannot move out of a shared reference" (lowered `_ => *read(&v, j)`); same for `struct Q { s: String }` over `ref Vec[Q?]` and over `ref Vec[Q]` with `true => Q { s: "b" }`; should print `a` (ADR-text-representation-v2 D13: text chosen in arms is copied where an arm is no view) or NK1131; traced: check_takes.nika an_element_given_away/an_element_taken_out skip a `to` of "bound to" ("not decided (#979)") and check_arm_leaves.nika hands_over_read_at returns early for text choices, while the emitter copies nothing.
Found: `fn pick(v: ref Vec[String?], j: i64) -> String? { let n = v[j]; return n }` gives NK1343 rustc mismatched types (lowered `let n = unsafe{proven::read(&v, j)}` is `&Option<..>`, checker types `n` as owned `String?`); same for `struct Q { s: String }` over `ref Vec[Q?]`; should be refused NK1104/NK1131 as `let n = v[j]` over `ref Vec[String]` is (NK1104); traced: check_core_stmt.nika check_core_stmt_let bound typing has no `Ty::Nullable` arm for a lent list's element (the `for` path has it, #2902) and over_a_lent_part excludes `String?`.
Needs: none
Changelog: An option element of a list lent to a function, handed back by value (`return v[j]` out of `ref Vec[String?]`), is refused with NK1131 and its `.clone()` help instead of an internal compiler error.
Issue: ok
Friction: `nikaia fmt` on check_core_leaves.nika re-indented 8 unrelated continuation blocks (`&& ... {` bodies) of HEAD, so its output was dropped and only the own hunk kept; pre-push fmt is green on the unformatted HEAD text.
Disk freed: 0 (cache 2.1G, disk 15G free, no new entry over 100 MB)
Reviewed: 547e9566be64850b32355f2647472387ca74154856a73e558551106a2a019674
Pushed: local 21f77edd79941424c43fbbc87deb2a1d01c75299
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
