Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_programs_own_drain_is_its_own.nika tests/compiler/tests/a_programs_own_drain_is_its_own.stdout
Commit: A program's own method named drain is called as declared, in a for and as a value
Body: The emitter wrote every zero-argument `.drain()` as Rust's `.into_iter()` (and took the kept-drain path) by name alone, also outside a `for` (`let v = b.drain()` drew the same NK1343). Both sites in `emit_core_method_call_body` (emit_core_calls.nika) now skip it when the call the checker resolved (`facts.method_callees`, e.g. `Bag::drain`) is a function of the program's own ledger (new `emit_call_is_own_method`). Own `iter`, `keys`, `values`, `into_iter`, `pop`, `remove` already worked (probed before the change); the test covers own `drain`/`iter`/`keys` and std's `Vec.drain` beside them. No lowered file other than emit_core_calls.rs changed, so std's drains are emitted as before.
Fixes: #3621
Pushed: local 80893312faccdbffac1336a25cec2dc663069cf0
Tests: new a_programs_own_drain_is_its_own failed on $NIKAIA_OLD (NK1343 "`Bag` is not an iterator" at the `for`), passes --both-settings; --filter drain 18 ok; for_takes 5, list_buffer_ops 1, extends_from 3, a_for_mut 17, a_kept_lazy_step 3 ok; clippy -p nikaia-compiler clean; pre-push green (expectations 947 tests)
Gate: green
Deviation: none
Found: A program's own method named `len` gets ` as i64` appended: `struct Bag { items: Vec[i64] }` / `impl Bag { fn len(mut self) -> Vec[i64] { let out = self.items.clone()` / `self.items = []` / `return out } }` / `fn main() throws { let mut b = Bag { items: [1, 2] }` / `for x in b.len() { println(x) } }` gives NK1343 "`i64` is not an iterator" (lowered `for x in b.len() as i64`), should print 1 and 2 as the same method named `emptied` does; suspected: `is_length` (emit_ops.nika) by name alone, used in `method_emits_as_cast` (emit_exprs.nika) and `emit_core_method_call_body`; the check: guard it with the callee in `facts.method_callees` as #3621's fix does for drain.
Found: A program's own method named `clone` with another result loses to Rust's derived `Clone`: the same `Bag` with `fn clone(mut self) -> Vec[i64] { ... }` and `for x in b.clone() { println(x) }` gives NK1343 "`Bag` is not an iterator" (lowered `b.clone()` resolves to `Clone::clone(&self)` before the inherent `&mut self` method), should print 1 and 2; traced: Rust's method probe finds the `&self` trait method at the `&Bag` autoref step before the inherent `&mut self` one; a fix would write the call as `Bag::clone(&mut b)` or refuse the name; no decision yet whether an own `clone` that is not a copy is allowed.
Needs: none
Changelog: A method a program declares named `drain` is called as declared, in a `for` and as a value, instead of being written as `std`'s list drain (NK1343 before).
Issue: complete
Owner: none
Comment: none
Friction: target/fast/nikaia's `nikaia fmt` rewrote all of emit_core_calls.nika (multi-line `if` bodies re-indented one tab less, 729+/681-), so the file at HEAD is not in the built fmt's style; I kept HEAD's text and wrote my lines without a multi-line condition.
Disk freed: none (target/nikaia-project-tests 560M, / 46G free, no new entry over 100 MB)
Reviewed: 2493a5a406a7f792974920baf9cf0f3ed6e5736b5d34e96c34201746792824fe
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
