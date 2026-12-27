Result: done
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs tests/compiler/tests/float_literal_receiver.nika tests/compiler/tests/float_literal_receiver.stdout 
Commit: A method on a float written in literals only is typed f64
Body: `fn main() throws { println(f"{2.0.ln()}") }` exited 101 at rustc "can't call method `ln` on ambiguous numeric type `{float}`"; Part I 2.2 says a float literal is an `f64` unless its use asks for `f32`. Cause traced: the checker typed `2.0` as `f64` (check_core_expr) but nothing wrote that type, so `2.0.ln()` and `let y = 2.0; y.ln()` reached rustc as `{float}` (integers have the open-number machinery, floats had none). Fix: check_core_method_literal records the float literals of an f64 receiver written in literals only (`check_core_method_float_literals`: literals, unary minus, arithmetic) in `unsigned_literals` as `f64`, which emit_expr's `LitFloat` arm now writes as a suffix (`2.0f64.ln()`); check_core_stmt_let writes `: f64` (number_lets) on a single-name untyped `let` of such a value. An `f32` position (`half(3.0)`) stays unsuffixed. The issue's snippet without `throws` is NK2605 by ADR-392, so the test uses `fn main() throws`.
Fixes: #3316
Pushed: local f32c4e5fcf428ed1d93d5ce23d8dd0496aa8c003
Tests: new tests/compiler/tests/float_literal_receiver.nika (2.0.ln(), 2.5.floor(), (2.0 + 2.0).sqrt(), (-1.5).abs(), let y = 2.0 then y.ln(), a reassigned let mut, an f32 argument) FAILED on $NIKAIA_OLD (six rustc `{float}` errors), passes --both-settings on the new binary; `nikaia test --filter` float (6), num_ (10), literal (109) all pass; lower-std fixpoint stable (lowered diff md5 same after the second build); clippy -p nikaia-std --features compiler -D warnings clean; pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A method called on a float literal (`2.0.ln()`) or on a name bound to float literals only (`let y = 2.0; y.ln()`) compiles; the literal is written as the `f64` Part I 2.2 makes it.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G, / 5.7G free, no new entry over 100 MB)
Reviewed: 6d19d5827c98e47298f14a3f83d62367ed42822da0556f0b84244c8ca2a5ad4e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
