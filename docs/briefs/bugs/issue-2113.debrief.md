1. **Most cost:** one wasted build cycle, about 10 minutes. I put the guard on `Ty::Fn` without first checking what type the checker gives `String` used as a value. It was unknown, so the first build changed nothing. A 10-second `let x: i64 = String` probe on the old binary would have shown this. Next came a clippy failure: my lowered `match` on `null`/`else` tripped `redundant_pattern_matching`, which cost a third cycle.
2. **Looked up:** where method calls fall through when nothing stops them (the `!has_name` branch in `check_core_call_on`), where a name used as a value gets its type (`function_as_a_value`), and that the ledger keys `String()` as `String::new`. Also that `nikaia test --filter` takes plain text, one flag per name, not a regex.
3. **Checks:** probes on the old and new binary, three `lower-std` and build cycles, the new test's fails-before run, 17 neighbour tests in both settings, clippy twice, pre-push. Wasted: the first cycle (wrong hypothesis), and one test loop run with `^name$` filters, where every test "failed" because the filter matched nothing.
4. **One change:** in builder.md's probe-matrix rule, add "for a checker fail-open, first print the type the receiver really has (assign it to a wrongly typed `let`) before choosing where to guard".
5. **Issue judged:**
   - `wrong I7`: the issue suspected `check_core_call.nika`. The cause was in `check_decls.nika` (`function_as_a_value`) and `check_core_call_on.nika`. It was marked suspected, so this is only a hint that missed.
   - `knowledge: Probes | a std type's name used as a value (`String`, `Vec`) had no type in the checker before c15024068, so checks that fire on types never saw it.`
6. **Traps for the next builder:**
   - `Fact: Lowering and lower-std | a Nikaia match of an option on `null => false, else => true` lowers to a match that clippy -D warnings refuses (redundant_pattern_matching); write `x != null`, which lowers to `.is_some()`.`
   - `Fact: Core | `nikaia test --filter` matches plain text, not a pattern: `^name$` matches nothing and reads as a failure; give one `--filter NAME` per test.`
   - `Fact: Probes | to see the type the checker gives an expression, write `let x: i64 = EXPR` and read the NK1103 message (`This value is `fn() -> String sync`…`).`
7. **Work area:** `Fact: none` (no topic section was named and none applied).
