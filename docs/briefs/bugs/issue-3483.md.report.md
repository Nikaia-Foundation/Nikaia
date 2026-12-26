Result: done
Files: crates/nikaia-compiler/src/check_members.nika crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/emit_items.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_members.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_items.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_catch_arm_naming_the_grammar_error_takes_only_it.nika tests/compiler/tests/a_catch_arm_naming_the_grammar_error_takes_only_it.stderr tests/compiler/tests/a_catch_arm_naming_the_grammar_error_takes_only_it.stdout tests/compiler/tests/a_pattern_of_the_other_shape_is_refused.nika tests/compiler/tests/a_pattern_of_the_other_shape_is_refused.stderr tests/compiler/tests/a_positional_pattern_of_a_struct_is_refused.nika tests/compiler/tests/a_positional_pattern_of_a_struct_is_refused.stderr
Commit: A pattern of the other shape is refused, and a catch arm naming ParseError takes only it
Body: Checker (check_members.nika a_pattern_of_the_other_shape): NK1253 refuses `P(x)` on a struct or a named variant (std's ParseError(e) among them) and `E::A { n }` on a positional variant; all three reached rustc as NK1343; `E::A { .. }` naming no field stays accepted (the compiler's own Expr::LitFloat { .. }). Lowering: member_of (emit_items.nika) and the whole-type pattern (emit_core_match.nika emit_core_pattern_written) took a bare name as a type only for an error the program declares (error_kind == 1), so std's module-less ParseError fell to the catch-all: `ParseError { .. }` was copied into the io::IoError half (NK1343 mismatched types) and `ParseError =>` lowered as a binding that also took the io error; both now take error_kind != 0.
Fixes: #3483
Tests: three new tests fail on $NIKAIA_OLD (374121a39) with NK1343 (mismatched types; expected tuple struct, found struct `ParseError`; three rustc errors) and pass on both settings now; filters pattern (23), catch (67), a_bare_path_of_a_variant, grammar_entry_beside, parse_error, catch_arm, match_error pass; lower-std fixpoint clean; clippy, cargo fmt, pre-push (expectations 897) green
Gate: green
Deviation: the fix also covers the lowering defect behind the issue's probe (a bare `ParseError =>` caught the io error too), not only the checker refusal
Found: `grammar G { entry rule Top -> i64 = d:dec[i64](digit+) -> { d } }` / `fn f(s: String) -> i64 throws { let n = G::Top(s); println(f"{n}"); return n }` / `fn main() throws { f("x") catch { ParseError { line } => println(f"refused: {error}"), else => println("other") } }` gives today (target/fast/nikaia run, HEAD+fix) NK1343 "struct `nikaia_std::grammar::ParseError` does not have a field named `line`" and NK1343 "pattern requires `..` due to inaccessible fields"; should be a checker refusal of the field std.contracts does not declare (NK1343 is an internal error); suspected: the struct-pattern field checks (check_patterns.nika a_struct_pattern_that_leaves_fields_out) do not cover library types without declared fields, unverified
Needs: none
Changelog: Fixed: `P(x)` on a struct, `E::B(x)` on a variant with named fields and `E::A { n }` on a positional variant are refused with NK1253 instead of failing in rustc; a catch arm `ParseError { .. }` or `ParseError =>` beside an io error takes only the grammar's error (#3483)
Issue: meets I5-I7; its Found left the cause unknown; traced to the `error_kind == 1` tests in member_of and emit_core_pattern_written
Owner: none
Friction: lower-std with the new binary refused the compiler's own `Expr::LitFloat { .. }` until the rest-only form was exempted, and lowering then needed $NIKAIA_OLD because the stale binary held the stricter check; costs one extra cycle
Disk freed: none (cache 2.0G, disk 5.0G free of 252G, no new entry over 100 MB)
Reviewed: b605ae6ef4149d26c19b1d30885e520696097b8e125aa38f79a8dfa629a1802e
Pushed: local 402cc823a89f6c17381dd4a2afb6fb0e1c718a64
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-16: auto-accepted (Result/Deviation as written)
