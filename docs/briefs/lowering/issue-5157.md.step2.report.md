Result: partial
Files: crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/code_that_can_fail_is_refused_where_a_field_is_given_it.nika tests/compiler/tests/code_that_can_fail_is_refused_where_a_field_is_given_it.stderr
Commit: lowering: a lambda that can fail is refused in a `with` and in a field's list of code, as in a literal's field
Body: `one with { run: fn(x) { boom(x) } }` and `All { all: [fn(x) { boom(x) }] }` into a field typed without `throws` ended in NK1343; each is now NK1102 (Part I 7.1), as a literal's field taking the lambda itself is.
Part: #5157
Gate: green
Reviewed: 938f68787c690d5a4ba09d418c7332fd4c13135936856dc3b8eb7f3815f1ef1c
Pushed: local 41dfaa4639881d6fc714fa9e1c15669d34dfb7fb
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
