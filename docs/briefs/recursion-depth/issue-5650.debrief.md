1. Waiting cost the most: the two build and `lower-std` cycles (about 5-7 minutes each, while the driver's own check ran beside them), then about 20 minutes of pre-push and test filters. Finding the cause took few turns.
2. I had to look up ADR-351 D2-D4, ADR-error-sets-1 D1-D2, `throws.nika` (`throws_places`, `params_as_places`), and the commit for #5044 (`sure_called`), which had fixed the same thing for calls by name.
3. Useful: the probe matrix on the old binary, the known-defect test, the fixpoint, pre-push, clippy, `unproved`, and the filters `code`, `throws` and `function_value`. Largely wasted: the broad filters `catch` and `fail` (260 tests, no fault of mine found), and the first build, repeated because I ran `nikaia fmt` on `throws.nika` and removed its unrelated hunks only after that build.
4. In builder.md: after `nikaia fmt` on a compiler `.nika`, drop the hunks that are not yours before the first `lower-std`, which saves one build cycle.
5. What the issue lacked:
   - `wrong I7`: the suspected trait origin is one of five shapes; a `pub` function's parameter, a function used as a value, a published field and a field given a call's result fail without a trait.
   - `rules-gap`: the related fix for #5044 was not named; it held the rule to extend.
   - `knowledge: Lowering and lower-std | The error set of a function field or code parameter is settled in throws_places and params_as_places of throws.nika, and read at the call in check_core_a_called_field (check_core_args.nika).`
6. Traps:
   - `Fact: Lowering and lower-std | A place of code whose type has no throws settles to the empty error set (throws_never_fails in throws.nika, 53c8ef3a), so an NK2605 naming from(F::p) or ? on such a field is a defect.`
   - `Fact: Core | tests/compiler's a_failing_call_in_another_file_is_named is red with the binary of 2a15700007 too (2026-12-27), so a red there alone is not your change.`
7. `Fact: none`
