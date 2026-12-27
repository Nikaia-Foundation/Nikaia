Result: done
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/keeps.rs tests/compiler/tests/keep_return_in_expression.nika tests/compiler/tests/keep_return_in_expression.stdout
Commit: A return inside an expression hands a keep parameter back as a return statement does
Body: probe `fn moved(keep line: String) -> String { let m = line.find(";") ?? return line; return f"{m}" }` gave NK1334 + NK1104 on a HEAD build (b551321bc), should compile by ADR-views-3 D2 as the `if .. { return line }` form does; traced and confirmed: keeps.nika keeps_expression arm Expr::Return only walked its value, never hand_over_maybe as Stmt::Return does when !context.returns_a_view; the arm now does both. Lambda bodies were already walked through keeps_block, so no new shape changes there.
Fixes: #2285
Tests: new tests/compiler/tests/keep_return_in_expression (find and trim twin) failed on the unfixed binary (NK1104 twice) and passes --both-settings; tests/compiler --filter keep 108 passed; lower-std fixpoint stable (lowered.rs and keeps.rs unchanged after the second build); clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `return` inside an expression (`p.find(";") ?? return p`) now counts as keeping a `keep` parameter, as a `return` statement does.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (project-tests cache 1.9G, disk 5.6G free)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: d4234de0fbdbb5a2d90286b4924e3809b533b9ec1a0d1efee7096e8fe90a68d8
Pushed: local 7c87e92ae89796362da3532a2c64a1fa0e3651d0
