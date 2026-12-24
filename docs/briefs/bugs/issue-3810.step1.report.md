Result: done
Files: tests/compiler/tests/known/a_lent_value_put_into_a_variant_is_refused.nika tests/compiler/tests/known/a_lent_value_put_into_a_variant_is_refused.stderr tests/compiler/tests/known/for_takes_elements_a_method_or_a_variant_keeps.nika tests/compiler/tests/known/for_takes_elements_a_method_or_a_variant_keeps.stdout tests/compiler/tests/known/for_takes_elements_a_package_function_keeps.nika tests/compiler/tests/known/for_takes_elements_a_package_function_keeps.stdout 
Commit: known defects: a `for` at a list's last use lends where a path, a method or a variant keeps the element
Body: A `for` over a list nothing reads later lends where the body hands the element to another package's function (`lib::enrol(team, one)`), an associated function, a method or a variant, NK1102 (NK1343 for the variant) where ADR-views-v5 D34 says the loop takes the elements; and a lent value put whole into a variant is NK1343 where a struct's field refuses it with NK1106.
Part: #3810
Changelog: none
Tests: all three fail on $NIKAIA_OLD
Gate: green
Reviewed: c59eae0a81d42244e29f9b699ed075bab8759066cfa9d11534534e62afe990d8
Pushed: local 86bd292e6dbd4871e6b95edbd8d6dbba163fd1ab
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
