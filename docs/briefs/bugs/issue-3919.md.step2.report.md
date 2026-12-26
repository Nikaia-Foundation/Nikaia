Result: done
Files: crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_list_handed_to_a_nested_literal_that_stays_is_read_again.nika tests/compiler/tests/a_list_handed_to_a_nested_literal_that_stays_is_read_again.stdout tests/compiler/tests/known/a_list_handed_to_a_nested_literal_that_stays_is_read_again.nika tests/compiler/tests/known/a_list_handed_to_a_nested_literal_that_stays_is_read_again.stdout tests/compiler/tests/a_nested_literal_that_leaves_keeps_its_list.nika tests/compiler/tests/a_nested_literal_that_leaves_keeps_its_list.stderr
Commit: A list parameter moved into a nested literal or a variant that stays in the function is not kept
Body: The issue's own probe already printed 0 and 1 on develop: a46ef93c5b (Fixes #3940) made a caller hand over a copy where the callee only builds a value that stays. The same rule (ADR-views-v5 D5, "A struct literal, a variant's value, a tuple or a list") still failed one level deeper: keeps.nika looked only at a parameter standing directly in a literal's part. keeps_held_of now asks each part in turn (keeps_held_in), a variant's value holds its parts as a tuple does, and what an arm takes out of such a value stands for the parameter, so `match r { R { t, .. } => all.push(t) }` is seen as a keep, which it was not before. A number read off the literal's local takes nothing. The ledger's own keeps column is unchanged.
Fixes: #3919
Changelog: A list or struct handed to a function that only puts it into a nested literal, or into an enum's variant, that stays there can be read again after the call, where it was refused as kept (NK2105) (ADR-views-v5 D5, #3919).
Gate: green
Reviewed: dd4b9ce464eb4fe275c6f9100db451b0de50414e9747b6bcdb30f596484d099c
Pushed: local 8eba72db4f499365011f18b356707685c018c13b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
