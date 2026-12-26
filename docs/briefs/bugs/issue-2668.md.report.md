Result: done
Files: crates/nikaia-std/src/compiler/emit_core_wide.nika crates/nikaia-std/src/compiler/emit_exprs.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_wide.rs crates/nikaia-std/src/compiler/lowered/emit_exprs.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_num.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs tests/compiler/tests/wide_makers_need_no_parentheses.nika tests/compiler/tests/wide_makers_need_no_parentheses.stdout tests/compiler/tests/wide_makers_need_no_parentheses.stderr
Commit: Wide's makers come out without the parentheses rustc warns about
Body: emit_wide_call wrapped Wide::of, product and from_halves in an outer pair of parentheses (`let __wide: i128 = ((a) as i128);`), which rustc's unused_parens reported as `Unnecessary parentheses around assigned value.` at the user's line. The makers now come out bare (`(a) as i128`), and emits_as_cast counts a recorded Wide maker (emits_wide_maker, keyed by CheckFacts.wide_calls) as a cast, so emit_core_nested and emit_core_postfix_base still parenthesise it where a cast needs it (left of `<`, beside a unary operator, before a postfix). Probe `let n = Wide::of(a).narrow() ?? 0` printed the warning and 3 on HEAD cdb16b454; it prints only 3 now. The logic package's sv_num.rs and sv_simplex.rs re-lower without the extra parentheses.
Fixes: #2668
Pushed: local 954ca213474b429a97fa58e6e7a71fc41afbaacb
Tests: new tests/compiler/tests/wide_makers_need_no_parentheses (of, product, from_halves in a let, as a receiver, both sides of < and ==, ?? fallback; empty .stderr) failed on $NIKAIA_OLD with 7 unused-parentheses warnings, passes now; nikaia test --both-settings --filter wide 22/22 green; lower-std fixpoint stable (second run moved only my files); pre-push green; no Rust changed, so no clippy
Gate: green
Deviation: none
Found: Wide's `?.` after a method that gives Wide[T]? is rustc NK1343: `fn main() throws {\n\tlet a: i64 = 3\n\tprintln(Wide::of(a).add(Wide::of(a))?.narrow() ?? 0)\n}` with `nikaia run` (HEAD cdb16b454) gives `error[NK1343]: Internal compiler error.` with `Rustc output: no method named `narrow` found for reference `&i128``; it should print 6 (Part I 2.2: add gives Wide[T]?, narrow gives T?). Suspected: emit_expr.nika's Expr::SafeMethod goes to emit_core_safe_method, which never calls emit_wide_call (emit_core_wide.nika); check whether check_core_wide.nika records wide_calls for a SafeMethod node at all
Needs: none
Changelog: Fixed: a program using `Wide::of`, `Wide::product` or `Wide::from_halves` no longer gets rustc's "Unnecessary parentheses" warning for parentheses it never wrote.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 556M, disk 11G free, no new entry over 100 MB)
Reviewed: 63b2885b53d7ef55c13bbf3334e5a4cf02dc3ac04fbb53d43bfa6f05e006c0fb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
