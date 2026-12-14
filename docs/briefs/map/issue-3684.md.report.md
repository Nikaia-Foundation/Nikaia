Result: done
Files: crates/nikaia-std/src/compiler/bounds_rules.nika crates/nikaia-std/src/compiler/bounds_shape.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_rules.rs crates/nikaia-std/src/compiler/lowered/bounds_shape.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_let_mut_of_a_call_is_read_through_its_fields.nika tests/compiler/tests/a_let_mut_of_a_call_is_read_through_its_fields.asserts tests/compiler/tests/a_rule_claimed_before_a_call_inside_an_operand_is_proved.asserts tests/compiler/tests/an_element_write_keeps_a_length_invariant.asserts
Commit: The rule search types a value bound to a checked literal or written with a generic struct of the program
Body: The write that dropped `T.mask` was `g.mask` in `main` (the frame of `G::grow`), not `grown.mask`: a literal of a type with a rule is rewritten after parsing into `{ let g = G { … }; assert(…); g }` (`tr_checked_literal`), so `rules_typed_lets` never saw a struct literal, and its inner `let g` made `main`'s `g` bound twice; an untyped receiver drops its field in every type (`rules_outside`). `rules_typed` now reads the bound counts (`shape_bound_counts`, `bounds_shape.nika`, instead of a whole `shape_of`), types a `let` of a checked literal by its type (`rules_checked_literal`), counting the literal's own inner binding of the same name as the same value, and types a name written `G[K]` (a `let` or a parameter) as `G` where `G` is a generic struct of the program (never a `Vec[T]`, whose elements are `T`s). Re-recorded: the test says `T`: items <= mask "not found" again and gains a non-generic `H` beside the generic `G`; two `.asserts` now list `main` among the bodies that keep `T`'s rule, since its `let mut t = T { … }` is now known as a `T` and checked.
Fixes: #3684
Pushed: local faf891e187426854b7b0a91e9cff171653bc6fc1
Tests: a_let_mut_of_a_call_is_read_through_its_fields re-recorded, fails on $NIKAIA_OLD (3ae5bef62597: `not looked for` `T` and `H` mask); 55 tests with type rules or struct rules run by filter, 3 changed and re-recorded (the two above list `main`); lower-std fixpoint unchanged; pre-push green incl. expectations (825 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A literal of a type with a rule, and a value written with a generic struct of the program's (`G[K]`), are known by their type in the rule search, so a write of `g.mask` no longer counts against another type's `mask`: `T`'s rule over `mask` is looked for again beside a generic `G` (ADR-369 D4, #3684).
Issue: wrong I7: the issue's cause (a write of `grown.mask` in `G`'s method counted against `T`) was not the one: `grown` is typed once `G[K]` is; the dropping write was `g.mask` in `main`, untyped because a checked literal is a block whose inner `let g` also makes `g` bound twice
Friction: none
Disk freed: none (target/nikaia-project-tests 6.3G, / 27G free; no new entry over 100 MB)
Reviewed: 76547e23135bc8592abf08f8dbbdbce31dd68c6eb8a178a1aa0f995f9d17a23f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
