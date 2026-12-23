Result: done
Files: crates/nikaia-compiler/src/tiers.nika crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/check_texts.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/tiers.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/check_texts.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_copied_list_has_the_tier_of_its_source.nika tests/compiler/tests/a_copied_list_has_the_tier_of_its_source.stdout tests/compiler/tests/an_element_list_is_linked_to_where_it_goes.nika tests/compiler/tests/an_element_list_is_linked_to_where_it_goes.stdout tests/compiler/tests/an_optional_list_of_text_views.nika tests/compiler/tests/an_optional_list_of_text_views.stdout 
Commit: text tiers: a list inside an option, a list or a map, or copied, has the tier of its text
Body: `container_of` follows `Vec[T]?` and a map `?` as the plain one (#2623), also past a `??` that adds no text, a `match` beside `null`, and handed to `std`. `whole_list` finds the declared list a value is, is inside of (`lists[1]`, `m.get(k)`, `m.values()`, a walked pair) or is a copy of, and the walk links it with its path; `push`, `insert` and `x[i] = v` flow there too (#980, #1167). Defects on the path fixed with it: `let c: Vec[String] = v.clone()` over views and `[[], ["q"]]` were NK1343, `[["q"], []]` was refused.
Fixes: #2623, #980, #1167
Tests: the three new programs and a_text_literal_in_a_hull_is_its_own (step 1, #3120) green at both settings, all four fail on the old binary; `tests/compiler` filters text, list, view, literal, lock, shared, hull, grammar, null, option, map, copy green but for 4 programs red on the old binary too (a_let_over_arms_of_a_lent_param_and_a_made_value_is_the_view, a_lent_copy_handed_on_beside_a_value_of_its_own_is_copied_out, a_locked_build_with_missing_entries_searches_nothing, a_function_that_starts_its_value_passes_an_option_sink); `it` filters tier, text, lock: 283 passed, 1 failed (proofs_file::locked_fails_on_a_file_that_does_not_answer_the_questions: the old binary, run by hand on that program, writes no answer to drop either); clippy, pre-push (expectations, 994 tests) green
Gate: green
Deviation: #2623, #980 and #1167 are one commit, not one each: they are one lookup (`whole_list`) in the same functions of `text_tiers.nika`; #3120 has its own commit
Found: none
Needs: none
Changelog: Text tiers follow a list inside an option, a list or a map, and a copy of one: a `Vec[String]?` takes views and literals as a `Vec[String]` does, `lists[1]` is handed to a `mut` parameter and pushed into, and `.clone()` of a list out of a map is a `Vec[String]`.
Issue: wrong I7: the cause (`container_of` returns null for a nullable type) holds, but the file is `crates/nikaia-compiler/src/tiers.nika`, not `crates/nikaia-std/src/compiler/tiers.nika`, and a list read back past `??` or `match` needed `source_of` and the payload binding too
Friction: `nikaia test` has no `--skip` though builder.md names it with a filter; `lower-std` run in a copied tree writes the checkout its binary was built from unless `--sysroot` is given; test runs rewrite the `toolchain` line of `nikaia.lock` in tests/compiler, packages/json, packages/parser-generator and examples/http (rustc 1.97.0 to 1.100.1), left uncommitted
Reviewed: aa358bfc47bd39e3a7e465b9906d46b0f75640b22139d369afcfc07ded3fcb04
Pushed: local d26b08d3facf1f1224db26648f3209f5119d55aa
Disk freed: own HEAD copy deleted; nikaia-project-tests 928M, free 50G, new entries over 100 MB: 619	target/nikaia-project-tests/rlib/4f5e82b28037485cc491ed169bc25cca188f24b803d0a186bcfb1230c4fffdd5 
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
Supervisor: 2026-12-23: auto-accepted (Result/Deviation as written)
