Result: done
Files: crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/emit_core_places.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs crates/nikaia-std/src/compiler/lowered/emit_core_places.rs tests/compiler/tests/a_caught_block_led_by_a_failing_call_runs.nika tests/compiler/tests/a_caught_block_led_by_a_failing_call_runs.stdout
Commit: Lowering: parenthesise a failing call that leaves to its catch at the left of an operator or a conversion
Body: Reproduced on develop acbae435e: `{ boom(3) + 1 } catch { error.code }` lowered to a block tail `{ match boom(3) { Ok(value) => value, Err(error) => break '__nikaia_caught_12 Err(error.into()) } + 1 }`, NK1343 "leading `+`"; it should print 3 (Part I 7.1). Cause (traced): `emit_core_binary` (emit_core_flow.nika) already put parentheses around a left side written as a `match` (a jumping `??`) but not around a call `emit_expr_breaks_out` writes as a `match`; `emit_core_cast` (emit_core_places.nika) put none at all, so `boom(0) as f64` failed too. A new `emit_flow_leads_with_a_match` covers both cases and is used for the binary left side (also on the `number_right` path) and the cast operand. Method chains (`boom(0).abs() + 1`), a right-hand call and `if` conditions already passed. The lowered tool files did not change apart from the two emitter files themselves.
Fixes: #2978
Pushed: local cad2a03e370446b611e24ff7388e38234a646421
Tests: new tests/compiler/tests/a_caught_block_led_by_a_failing_call_runs (+, nested +, two calls, ==, as f64 on both paths) FAILED on $NIKAIA_OLD (NK1343), passes --both-settings on the new build; `nikaia test --filter catch` 42/42 pass; lower-std fixpoint holds (the rebuild compiled nothing new); clippy -D warnings, cargo fmt and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Lowering: a `catch`-guarded block whose value starts with a failing call (`{ f() + 1 } catch { … }`, `{ f() as f64 } catch { … }`) now compiles; it was NK1343 "leading `+`".
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 6.5G free, no new entry over 100 MB)
Reviewed: 63ea8438f15a7155455467372b26478ce992b6472f40462f265d239b59c4c19f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
