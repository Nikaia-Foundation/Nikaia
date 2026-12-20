Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/bigint.rs crates/nikaia-std/src/compiler/emit_item.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_item.rs crates/nikaia-std/src/compiler/lowered/ty.rs crates/nikaia-std/std.contracts crates/nikaia-std/src/lib.rs tests/compiler/tests/an_ord_compare_of_a_std_type_is_callable_from_a_program.nika tests/compiler/tests/an_ord_compare_of_a_std_type_is_callable_from_a_program.stdout
Commit: emit: a public type's impl Eq/Ord/Hash methods are pub, so a.compare(b) reaches them from another crate; BigInt::compare lends other
Body: Probe `use std::bigint` / `println(bigint::BigInt::of(1).compare(bigint::BigInt::of(2)) == Ordering::Less)` gave NK1343 "method `compare` is private" at HEAD e5dfa83a1; now prints true (Part I, Ord: compare is callable). Two causes, both traced: (1) emit_item.nika's Eq/Ord/Hash branch emitted the inherent twin without pub; it now passes emit_item_public_type as `bridged`, as the ADR-288 D25 bridge branch already does, so a pub type's methods are pub (a dependency package's `impl Ord` called as `a.compare(lib::make(2))` failed the same way and now runs). (2) bigint.nika's compare took `other: BigInt` by value while the emitter lends it (&BigInt); std.contracts has no column for a lent by-value parameter (the by_value comment in tests/it/contracts.rs, #2706), so a caller passed it by value (rustc mismatched types). It is now `other: ref BigInt`, like every other BigInt method, and its std.contracts entry matches. The lowered ty.rs CodeNames eq/hash became pub, so clippy::should_implement_trait joins the tools module's allow list in lib.rs.
Fixes: #2832
Pushed: local 05f71826db685e1a557d1239135b55daf2053402
Tests: new an_ord_compare_of_a_std_type_is_callable_from_a_program failed on $NIKAIA_OLD (NK1343) and passes --both-settings; tests/compiler filters impl_hash, a_declared_type_is_a_hash_key, ord_, eq_ green (26); it contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources green; lower-std fixpoint clean; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An `impl Ord`'s `compare` (and `impl Eq`/`impl Hash`'s methods) of a public type can be called from another package or on std's `BigInt`.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, / 9.8G free, no new entry over 100 MB)
Reviewed: 3c52ba02103f741ec314b04485156c8305bd2c621efc28256fb012b50244f4f3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
