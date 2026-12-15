Result: done
Files: benches/map/README.md
Commit: benches/map: the figures of the five costs in the bench's own code against hashbrown
Fixes: #3700
Changelog: The map reference table loses five costs of its own against hashbrown - the control address kept, the room tested only on insert, the probe's result a found flag, the pairs handed out where they stand, brc's Stats merged in place: knuc 171.42M -> 156.19M Ir (std 149.99M), churn 18.23M -> 16.93M (16.16M), brc 257.87M -> 245.95M (294.72M) (#3700).
Reviewed: caf806bd14986d91f4a1988cd777faf037d3156902efc2b35f586ab3b2cf5ee7
Pushed: local f96eda6c34ca50cb5b98418bcab06d1d483c24e2
Body: Seven local commits: steps 1-5 of #3700 each as its own benches/map/reference.nika commit, one compiler fix (a generic `impl Iterator` type walks as a Seq: check_core_stmt_declared_walk substitutes the receiver's arguments from `state.arguments_of` into `next`'s item, test iterator_a_generic_declared_type_walks), and the README figures. Step 1 keeps one nullable `end: raw::PointerMut[Slot[K, V]]?` between the slots and the control bytes, with the slots running back from it as in hashbrown (a second nullable field beside `slots` cost +1.4 M in knuc). Step 4 is `drain(each: fn(keep Slot[K, V]) sync)`, since an `impl Iterator` walk measured +9 to +10 M in knuc (its `next` is not inlined). Step 5 changes `add`'s `plus` to `fn(mut V, V)`. Totals: knuc 171.42 -> 156.19 M Ir, churn 18.23 -> 16.93 M, brc 257.87 -> 245.95 M; std is 149.99 / 16.16 / 294.72 M.
Tests: Each step built with `nikaia build` (opt-level 3) and counted with callgrind, the three outputs the same as the start byte for byte; `nikaia check` of the bench on each step. For the fix: `nikaia test --both-settings --project tests/compiler --filter iterator` 12 passed and `--filter collect_of` 3 passed; the new test failed on $NIKAIA_OLD (NK1245 at `collect()`); lower-std fixpoint held after the rebuild; pre-push green including expectations (834 tests).
Gate: green
Deviation: Item 1 keeps the control address as the table's only pointer (`end`, typed as a slot pointer, slots indexed back from it as hashbrown does), not beside `slots`: beside it, as a second nullable field, it measured 172,826,468 Ir in knuc against 171,418,796 before; one nullable struct holding both draws NK2105 (a struct is never copied).
Deviation: Item 4 iterates through `drain(fn)`, not a `for` over an iterator: a generic `impl Iterator` walk `Pairs[K, V]` measured knuc 169,366,874 Ir (group mask) and 168,076,470 (byte at a time) against 158,955,635 for the `Vec` it replaces.
Found: A generic struct whose type parameter no field uses passes the checker, then rustc refuses it: `struct Tag[K] {\n n: i64,\n}\nfn main() throws {\n let t: Tag[String] = Tag { n: 1 }\n println(t.n)\n}` via scripts/probe.nika gives NK1343 "Rustc output: type parameter `K` is never used" and "type annotations needed", exit 101. It should either be refused with an NK code or run (an emitted PhantomData); no decision yet. Suspected: the struct emission in emit_item.nika (not traced).
Found: Indexing a list of a generic `T` by value lowers to a move out of a borrow: `fn second[T](xs: Vec[T]) -> T? {\n\treturn xs[1]\n}\nfn main() throws {\n\tlet v: Vec[i64] = [1, 2]\n\tprintln(second(v) ?? 0)\n}` run with `nikaia run` gives NK1343 "Rustc output: cannot move out of a shared reference", where the checker should refuse the move (as NK1102 does for a concrete non-copy element) or the program should print 2; the cause is unknown.
Needs: none
Issue: wrong I7: the five figures are not what the changes saved: measured 1.4 M (control pointer, issue 6.0 M), 2.2 M (growth_left, 4.0 M), 8.9 M (probe result, 4.6 M), 2.8 M (take_pairs, 1.5 M) in knuc and 4.9 M in brc (Stats, 9.9 M); broke I5: item 1 says "next to slots" without saying how an empty table holds a second pointer, and with no null-free form for it (ADR-pointers-v1 D17 is decided but not built) the issue's own form costs Ir
Owner: none
Comment: none
Friction: A cut of a raw pointer is a view of that pointer, so handing the same `PointerMut[u8]` to a method while the cut lives draws NK2305 (`self.holds(control, ...)` with `let ctrl = control[0..<n]` alive); passing `control.cast[Slot[K, V]]()` instead works; one turn.
Disk freed: scratch build trees under /tmp/claude/issue-3700 deleted; target/nikaia-project-tests 1.6G, / 33G free (53 %), no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
