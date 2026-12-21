Result: done
Files: crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_reads.rs tests/compiler/tests/known/a_lists_first_kept_as_a_string_of_its_own_is_refused_with_the_copy_to_write.nika tests/compiler/tests/known/a_lists_first_kept_as_a_string_of_its_own_is_refused_with_the_copy_to_write.stderr tests/compiler/tests/known/a_lists_first_or_last_of_options_is_one_option.nika tests/compiler/tests/known/a_lists_first_or_last_of_options_is_one_option.stdout tests/compiler/tests/a_lists_first_kept_as_a_string_of_its_own_is_refused_with_the_copy_to_write.nika tests/compiler/tests/a_lists_first_kept_as_a_string_of_its_own_is_refused_with_the_copy_to_write.stderr tests/compiler/tests/a_lists_first_or_last_of_options_is_one_option.nika tests/compiler/tests/a_lists_first_or_last_of_options_is_one_option.stdout tests/compiler/tests/an_element_read_handed_back_by_value.stderr 
Commit: checker: a list's first() or last() is read as its get is - one T? over a Vec[T?], copied out or refused where a T? of its own is kept
Fixes: #4563
Changelog: A list's first() or last() kept as a T? of its own is copied out where T copies and refused with NK1102 otherwise, as its get is - let f: String? = ys.first() over a Vec[String] names ys.first()?.clone() instead of an internal compiler error (NK1343), and over a Vec[T?] first() and last() are one T?, never a T?? (#4563)
Reviewed: de49b5f4d719d07d09d3901e3e269eb3c876f7c220ba75a367090a346847ea34
Pushed: local f11db45254f5c7973ea669cbe370f11683c4653b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
