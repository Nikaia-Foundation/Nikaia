Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/10-nikaia-light.md tests/compiler/tests/known/an_untyped_choice_between_lambdas_is_typed_by_its_use.nika tests/compiler/tests/known/an_untyped_choice_between_lambdas_is_typed_by_its_use.stdout tests/compiler/tests/an_untyped_choice_between_lambdas_is_typed_by_its_use.nika tests/compiler/tests/an_untyped_choice_between_lambdas_is_typed_by_its_use.stdout tests/compiler/tests/a_choice_between_lambdas_no_use_types_names_an_argument.nika tests/compiler/tests/a_choice_between_lambdas_no_use_types_names_an_argument.stderr tests/compiler/tests/a_lambda_of_an_untyped_choice_is_held_to_the_type_of_its_use.nika tests/compiler/tests/a_lambda_of_an_untyped_choice_is_held_to_the_type_of_its_use.stderr
Commit: A choice between lambdas bound by an untyped `let` is of its first use's type
Body: `check_core_stmt_lambda_by_use` asked only a lambda, never an `if`, a `match` or a block that comes to one, so each arm stayed a closure of its own below. Such a choice now takes the first function type the rest of the block says whole (a parameter of a function or a method, a field, the function's result, a `let` that writes its type, an assignment, an element of a list, through a second name too) and is kept as a `let` that writes that type keeps it. One no use types is `NK1245` naming an argument. `check_core_args_code_bound` is split out of `check_core_args_code_wanted`, so a generic parameter's copy is handed by value here as well.
Fixes: #5262
Tests: known defect moved into tests/ by `nikaia test --known`; two refusal tests; lambda, choice and function tests at both settings
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An `if`, a `match` or a block that chooses between lambdas may be bound by a `let` without a type: it takes the function type of its first use, as a lambda alone does. It was an internal compiler error. One that no use types is refused with `NK1245`, which names an argument and the type to write.
Issue: complete
Reviewed: 69884b84b552849e7f7964c32c9226f94d998a88366482ec02b9a03c9dd3e556
Pushed: local df2ba43a626796d29d7990539e0fc8b957433c48
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
