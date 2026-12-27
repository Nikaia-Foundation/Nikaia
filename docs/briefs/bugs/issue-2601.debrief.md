1. **Most time:** build cycles, not search. A doubled `.cloned()` in my first change got into `lowered/check_core_stmt.rs` and broke the next build. Fixing it took a second cycle, the line undone by hand, and a rebuild after an interruption.
2. **Looked up:** how a view of a tuple shows in `Ty` (it doesn't: `Ty::Tuple` has no view flag, `lent_walks` carries it); where `copied_walks` adds `.copied()` (`emit_core_calls.nika`, the end of the postfix emitter); ADR-231 D1 and ADR-384 D2 for the copy-or-refuse choice.
3. **Checks run:** the probe matrix on the old binary (8 shapes, which showed the text-tier cause was false); a fails-before run on `$NIKAIA_OLD`; filtered `tests/compiler` (124 programs, both settings); `lower-std` fixpoint; `cargo fmt --all`; pre-push. Wasted: my first filtered test run piped to `tail -25`, which cut off the summary, so I had to run it again.
4. **Change that saves the most:** builder.md's cycle should grep the lowered diff for the emitter change's own pattern before the build. A change that miscompiles itself then shows up before the rustc failure, not after.
5. **What the issue lacked:**
   - `wrong I7`: the suspected text-tier cause was false; a `Vec[(i64, i64)]` fails the same way.
   - `broke I7`: the probe had only text; one non-text shape would have settled the cause before any reading.
   - `knowledge: Checker and views | a lent tuple walk is told by flow.lent_walks on the receiver, since Ty::Tuple carries no view flag (#1303).`
6. **Traps:**
   - `Fact: Core | A cycle's first lower-std runs on the previous binary: an emitter change that also miscompiles the compiler's own .nika shows up only in the second lower-std's diff, so grep the lowered diff for the new output pattern before building again.`
   - `Fact: Checker and views | lent_walks also holds a cloned()/copied() step over a lent walk, so a rule keyed on it must exclude those steps or it doubles the copy.`
7. **Next builder in this area:**
   - `Fact: Checker and views | collect's emitter hooks are in emit_core_calls.nika (text_slot_collects near line 2292, copied_walks/tuple_collects at the postfix end); the checker sets them in check_core_method.nika after check_core_method_resolved (2026-11-30, a9d82583).`
   - `Fact: Checker and views | still open after a9d82583 (2026-11-30): ps.iter().cloned().collect() of text-literal pairs into HashMap[String, String], and ps.iter().collect() of a Vec[String] into HashSet[String] or Vec[String], both NK1343, suspected text_tiers.nika.`
