Result: done
Files: packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/src/logic_lia.nika packages/logic/tests/a_fact_at_i64_min_is_no_overflow.nika packages/logic/tests/a_fact_at_i64_min_is_no_overflow.stdout crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_lia.rs
Commit: logic: a fact at i64::MIN is read without overflow where the difference it needs fits
Body: Cause traced in packages/logic/src/logic_lia.nika: `lg_compare` made both `a - b` and `b - a` for every comparison, so `i64::MIN <= a` (which needs only `i64::MIN - a`) failed on `a - i64::MIN` and the query was Unknown(Overflow); and `lg_sub` negated its right side first, so `-1 - (a + i64::MIN)` overflowed on `-i64::MIN` though the difference fits. Now `lg_compare` makes only the difference(s) its kind needs (both only for `=`/`!=`) and `lg_sub` subtracts term by term with checked_sub. Probe (issue's, a test in a copy of packages/logic): `unknown Overflow` for low = -9223372036854775807 - 1 before, `proved` after; -9223372036854775807 and -5 stay `proved`. A goal of the form `i64::MIN <= a` itself still needs `a - i64::MIN` (constant 2^63), which i64 cannot hold, and stays Unknown(Overflow), since this solver counts in i64.
Fixes: #3102
Tests: new packages/logic/tests/a_fact_at_i64_min_is_no_overflow (3 shapes: `min <= a`, `a >= min`, `-1 <= a + min`) printed `unknown Overflow` for all three against HEAD's logic_lia.nika and `proved` after; whole logic package 56 passed 0 failed (scratch copy, $NIKAIA_OLD); lower-std old+new binary no refusal, second build + lower-std fixpoint unchanged; cargo fmt --all; clippy --all-targets -D warnings; package ledgers (nikaia.derived, nikaia.lock) rewritten by `nikaia build` in packages/logic; pre-push green (badges stale, the driver's)
Gate: green
Deviation: none
Found: A lambda whose parameter is not `mut` but takes its type from a `fn(T)` parameter can change that parameter, and the checker accepts it, so rustc refuses the lowered code (NK1343) where a named function gets NK1138. Probe (`nikaia run a.nika`, target/fast/nikaia from HEAD 4edee9858 + this fix): `struct Box { n: i64 }` `impl Box { fn bump(ref mut self) -> i64 { self.n += 1  self.n } }` `fn ask(f: fn(Box) -> i64) throws { let mut b = Box { n: 1 }  println(f(b)) }` `fn main() throws { ask(fn(b) { b.bump() }) }` gives `error[NK1343] ... Rustc output: cannot borrow *b as mutable, as it is behind a & reference`; the same with the body `b.n = 5  b.n` gives NK1343 `cannot assign to b.n, which is behind a & reference`; `fn g(b: Box) -> i64 { b.bump() }` gives NK1138 as it should (ADR-094 D3: a parameter changed without `mut`), so the lambda should get NK1138 too. Cause traced: `lambda_parameter` in crates/nikaia-std/src/compiler/check_notes.nika sets `local.without_mut` only when `self.flow.at_a_write_door`, so a lambda outside a door is never asked; widening it may refuse existing std code, so a run must lower-std-check it.
Needs: none
Changelog: logic: a query whose fact holds the constant i64::MIN (`i64::MIN <= a`) is no longer Unknown(Overflow): a comparison makes only the difference it needs, and a subtraction no longer negates its right side first (#3102).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: scratch copy target/ of packages/logic deleted; target/nikaia-project-tests 2.7G, / 5.8G free, no new cache entry over 100 MB
Reviewed: c89951cde3ad7cb3d0d5e925ea1dcbbcdac8efa5eca5f1d2c34a9997e440f894
Pushed: local 050cc1c70d26db92417109a7fd455f35fa9a4061
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
