Result: done
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_function_stores_a_view_through_a_lent_lock.nika tests/compiler/tests/a_function_stores_a_view_through_a_lent_lock.stdout tests/compiler/tests/known/a_function_stores_a_view_through_a_lent_lock.nika tests/compiler/tests/known/a_function_stores_a_view_through_a_lent_lock.stdout
Commit: views: a view stored through a lent lock is recorded and tied to what the lock holds
Body: `places_of` took only `mut` parameters as places, so what `update`, `access` or `set` put in a lent `Locked` or `SharedMut` was in no `stores` and the signature had no lifetime. A lent parameter whose type holds a lock and a view is a place now, also through a field, a local, a `for` and an own method. The emitter writes it `c: &Crossing<Vec<&'a str>>`: the loan of the lock is the call's, only what it holds is tied. The first commit, 7ce0aa56, added the known defect; this one moves it to `tests/`.
Fixes: #5668
Tests: the new test failed on the unfixed binary (NK1343) and passes now; `nikaia test --both-settings` 184 passed (the 145 programs with a lock, the stored_into, into_a_mut_, pushed_into and tether ones); `it` 168 passed (lock_*, shared, stored_views, tethers, views_*, units::emit, units::proofs); clippy, fmt, unproved --check, lower-std fixpoint clean
Gate: green
Deviation: none
Found: a lock built inside `Shared(..)` is refused by rustc, with no view involved. Probe, `nikaia run q4.nika`: `struct Host { cell: Locked[Vec[i64]] }` / `fn main() throws {` / `	let host = Shared(Host { cell: Locked([]) })` / `	println(host.cell.get().len())` / `}`. Today NK1343 "mismatched types, expected `Locked<List<i64>>` found `Locked<List<_>>`"; `Locked([1])` and `Locked[i64]` with `Locked(1)` fail alike. Expected `0`, as `let inner = Host { cell: Locked([]) }` then `Shared(inner)` prints. Cause traced in `nikaia lower` output: the field is a `lock::Crossing`, but inside `Shared(..)` the constructor is written `nikaia_std::lock::Local::weighed` (outside it `Crossing::weighed`); which function picks the count there is unknown.
Found: an owned-looking text parameter handed on to a function that stores it through a lent lock is refused by rustc. Probe: `struct Host { cell: Locked[Vec[ref String]] }` / `fn inner(h: ref Host, w: ref String) { h.cell.update(fn(mut v) { v.push(w) }) }` / `fn through(h: ref Host, w: String) { inner(h, w) }` / `fn main() throws {` / `	let word = f"x{1}"` / `	let host = Host { cell: Locked([]) }` / `	through(host, word)` / `	println(host.cell.get().len())` / `}`. Today NK1343 "`w` does not live long enough" at `inner(h, w)`; an own method `h.put(w)` fails alike. Expected `1`, as its twin with `cell: Vec[ref String]`, `mut self`, `mut h: Host` prints. Cause traced to the ledger: the storing function gets `keeps = ["w"]` (`keep w: ref String`) where the twin's has none, so `through` takes `w: String` by value; the place in `keeps.nika` is suspected, settled by tracing `classify` on the captured `w`.
Found: `set` on a lent lock of views takes an owned text unrefused by the checker. Probe: `struct Host { cell: Locked[Vec[ref String]] }` / `fn through(c: ref Locked[Vec[ref String]], w: String) { c.set([w]) }` / `fn main() throws {` / `	let word = f"x{1}"` / `	let host = Host { cell: Locked([]) }` / `	through(host.cell, word)` / `	println(host.cell.get().len())` / `}`. Today NK1343 "mismatched types, consider borrowing here" at `c.set([w])`; expected a Nikaia refusal, as the twin `fn through(mut c: Vec[ref String], w: String) { c = [w] }` draws NK1105 "items are their own ... items are views". Cause unknown.
Needs: none
Changelog: A function may store a view through a lock it is lent | `fn add(c: ref Locked[Vec[ref String]], w: ref String) { c.update(fn(mut v) { v.push(w) }) }` compiles, for `Locked` and `SharedMut`, through a field, `set` or an own method; it was refused by rustc (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 466ec6da3811036cf990dcbf62d36b18614141338b8e09d7bcaf4820e7b732e6
Pushed: local ac0f38880a16a86357555867ab634c8102822939
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
