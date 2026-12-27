Result: done
Files: crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_literal_name_into_a_kept_string_option_beside_is_refused.nika tests/compiler/tests/a_literal_name_into_a_kept_string_option_beside_is_refused.stdout
Commit: A name bound to a literal handed to a kept String? of another file is refused as for String (NK1102), not wrapped into a Some rustc refuses
Fixes: #2821
Body: A name bound to a text literal (`let mut help = "…"`, also plain `let`) handed to a `String?` parameter that a function of another file keeps was wrapped by `check_wrap_for` as `Some(view)`, and rustc refused it (NK1343, E0308). check_arguments.nika now judges a kept `String?` like a `String` (ADR-282 D3, D12, D22): NK1102, with the note "bound to the literal" and the help to declare `: String`. Direct literals, owned names, `let h: String? = "…"` and the one-file case behave as before.
Tests: new tests/compiler/tests/a_literal_name_into_a_kept_string_option_beside_is_refused ok with --both-settings; FAILED on the unfixed binary target/bins/f5838ccad528 (NK1343 where NK1102 is due); 15 related NK1102 programs (ownership_matrix_view_kept_*, shared_kept_parameter_refused, code_that_keeps_is_given_its_argument, a_map_insert_checks_an_option_value) ok; lower-std refuses nothing, fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text-literal name passed to a kept String? of another file is refused | `let help = "…"` passed to a `String?` parameter that a function of another file keeps is now refused with NK1102, which asks for `let help: String`, as for a `String` parameter. Before, it reached rustc as E0308 (NK1343).
Issue: wrong I7: the suspected cause (the std text-tier pass's type of an unannotated mut literal) is wrong. The defect is neither std-specific nor about `mut`: the checker wrapped a literal-bound view into a kept `String?` of another file, where ADR-282 asks for NK1102 as for `String`, traced to check_overflow.nika `check_wrap_for` via check_arguments.nika
Friction: none
Disk freed: 0 (cache 2.0G, disk 12G free of 252G, no new cache entry over 100 MB)
Reviewed: 7cbebe94077f8ec01b7b5549808cfc6110f5635755f61ba4e4d6652717754488
Pushed: local 840fd710e4342e6a0350c23adf3f89751ee1203c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
