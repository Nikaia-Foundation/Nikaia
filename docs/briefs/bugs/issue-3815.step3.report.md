Result: done
Files: crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_compound_write_through_a_narrowed_option.nika tests/compiler/tests/a_compound_write_through_a_narrowed_option.stdout
Commit: A compound write through a proved T? lends the option mut (NK1343)
Body: check_core_a_compound_write_to_a_map_slot (check_core_pilot.nika) checks the target a second time, and the second read of the narrowed name dropped the bit that says it is written through, so h.b.xs[1] += 2 borrowed the option shared. And emit_expr_narrowed takes back the & before as_mut().unwrap(), itself the reference: h.xs[1] += 2 lent a temporary.
Part: #3815
Pushed: local 9e082249d394ad2930c357cd2685d309d65f407d
Tests: a_compound_write_through_a_narrowed_option fails on $NIKAIA_OLD and on the commit before (NK1343), passes with the fix
Gate: green
Changelog: `h.b.xs[i] += v` where a test proved `h.b` not `null` writes through the option as `=` does; it was an internal compiler error.
Reviewed: ce94865ccebec8d250106f76691078014843a40c39a5e7404159bea5666851ea
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
