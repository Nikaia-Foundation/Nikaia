Result: done
Files: crates/nikaia-compiler/src/recursion.nika crates/nikaia-compiler/src/recursion_parts.nika crates/nikaia-compiler/src/measures_walk.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/measures_walk.rs crates/nikaia-compiler/src/lowered/recursion.rs crates/nikaia-compiler/src/lowered/recursion_parts.rs crates/nikaia/src/recursion_run.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/recursion_run.rs tests/compiler/tests/stack_report_parts.nika tests/compiler/tests/stack_report_parts.stdout
Commit: --stack: a part out of a function, a literal or a field, and the distance to a constant, are measures
Body: What a call hands on of its caller's parameters is found by `recursion_parts`, run for the reports only: a summary per function of what it hands back, a second size counting structs and variants only, the type handed, and the distance to a constant. It also corrects two wrong D: `f(x?.next)` on a parameter that may be null, and a part of a `mut` copy the body added to. E before/after: json 1/0, toml 4/0, yaml 12/12, parser-generator 99/74.
Fixes: #5534
Tests: stack_report, stack_report_parts (new; on the compiler of 224eda315a its output differs in 12 of 24 lines), terminates_report and the other *_report, an_order_through_a_field_of_the_language_is_no_recursion: green in both settings; clippy, fmt, pre-push, unproved, warnings green; lower-std at its fixpoint; `nikaia check` without --stack, callgrind: examples/1brc.nika 244.96 M to 245.00 M, a program with recursions 328.95 M to 328.88 M
Gate: green
Deviation: two files beyond the issue's list: crates/nikaia-compiler/src/recursion_parts.nika (new; the search for parts left the graph walk every build runs, so that only a report pays for it) and crates/nikaia/src/recursion_run.nika (calls it); recursion_stack.nika needed no change
Found: none
Needs: none
Changelog: **`nikaia check --stack` finds more recursions that end.** A part handed back by a function, put in a list or tuple literal, or read with `f.of(value)` at compile time now counts as a part, and a number counting to a constant is a measure, with the number of calls where the start is known. A recursion that hands on `x?.next` to a parameter that may be `null` is no longer called linear.
Issue: wrong I7: pairs of a map (`for (key, given) in item.more`) already gave a part before this work, D on 224eda315a; wrong I5: `value` in json is called at most 514 times (depth 0 to 513, the last throws), not 512
Friction: none
Reviewed: f7ee56577ea84c35da7e1dea5b2dd0b44b04b83767e2407fe748dc31bb1bfa92
Pushed: local 0cd8a4af4bf84eecc688474bfa7f67083c32b349
Disk freed: none (tests' cache 3.7G, 14G free)
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
Supervisor: 2026-12-26: auto-accepted (Result/Deviation as written)
