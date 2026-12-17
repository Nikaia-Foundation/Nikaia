Result: blocked
Pushed: none
Gate: green
Tests: the probe (tests/compiler/tests/known/lines_zipped_with_a_list_iter_bind_a_pair.nika, stdin `a b c`) on target/fast/nikaia built from 417571883: NK2701 "A `for` over a sequence of `(String, i64)` gives one value at a time, but you're binding 2"; `for p in io::lines().zip(xs.iter()) { println(f"{p.0} {p.1}") }` and `for p in ... { let (l, x) = p; println(f"{l} {x}") }` print `a 1`, `b 2`, `c 3`
Deviation: none
Found: `use std::io` / `fn main() throws { let xs = [1, 2, 3]; for (l, x) in io::lines().zip(xs.iter()) { println(f"{l} {x}") } }` gives NK2701 "A `for` over a sequence of `(String, i64)` gives one value at a time, but you're binding 2" on a binary built from 417571883; the issue expects `a 1`/`b 2`/`c 3`; the refusal is on purpose (check_fallible.nika `fallible_step`, traced, cites ADR-loop-failure-v2 §7: "One binding per fallible loop. A stream of pairs does not exist in `std`, and a `for (a, b)` over one is refused rather than guessed at"), but `Seq::zip` over a stream now makes such a stream, so whether a `for (a, b)` over a failing stream of pairs unwraps the step and then takes the pair apart (and how a loop-end `catch`, D8, sees it) needs a language decision, no decision yet
Needs: supervisor decision
Changelog: none
Issue: wrong I7: the item is no longer typed `(String, ?)` (it is `(String, i64)` at 417571883, To build 1 already holds); what refuses the probe is ADR-loop-failure-v2 §7's one-binding rule, which the issue does not name
Friction: none
