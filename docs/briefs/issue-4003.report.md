Result: done
Pushed: local 82f311f0 (one commit with #2996 and #3080)
Gate: green
Tests: a_function_named_in_a_step_inside_an_f_string_hole_is_the_lambda prints `2` and `12 and 3` --both-settings; on the unfixed binary the probe drew NK1343 (rustc: type mismatch in function arguments; count's trait bounds not satisfied); filters hole 46, map 163, filter 13, step 66 ok; clippy, fmt, pre-push green
Deviation: no Rust line added: the supervisor decision's call in `Parsed::hole` is not needed, since an f"..." hole is parsed by the grammar into the tree (`FPart::Hole`, ADR-309 D1); `Parsed::hole` parses only a dsl template's holes. named_steps.nika now walks `Expr::LitInterpolated`'s holes (named_steps_part). Nothing to list for #557 / #125
Found: none
Needs: none
Changelog: A function handed to a step by its name inside an f"..." hole is the lambda that calls it, as outside one: `f"{xs.iter().filter(pp).count()}"` prints its count where it failed in rustc
Issue: wrong I7: holes of an f"..." are not parsed later by `Parsed::hole`; they are in the tree from the parse, and `named_steps_expr` had no arm for `Expr::LitInterpolated`
Friction: none
