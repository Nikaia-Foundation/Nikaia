Result: partial
Pushed: none (nothing committed; the trust.rs draft is saved on local ref wip/4183-trust 40bb5381: trust.nika, the crate.contracts entry for contracts::infer_package_with, pub(crate) on it)
Tests: none run (nothing committed); probes below on target/fast/nikaia built from HEAD; the old-binary lower-std of the draft refused only its `contract.provenance!` (fixed in the wip draft)
Gate: green
Deviation: none
Found: a read of a `Vec[T?]` keeps the double nullable: `let v: Vec[String?] = ["a"]` then `let f: String? = v.first()` gives NK1103 "This value is a `String??` whose content is a view, but the `let` declares a `String?`"; `let f: String? = v.first() ?? null` gives the same NK1103; `v.first().flatten()` NK1125; `v.first()?.clone()` NK1245; `match v.first() { null => null, one => one }` NK1343 (rustc match arms have incompatible types). It should be `String?`: Part I 3.5 says "there is no `T??`" and that a read of a map whose values are `T?` is flattened (4.5). Suspected in check_core_ops.nika check_core_ops_coalesce (the result is the left side's inner type, never flattened) and in the typing of `first` on a `Vec[T?]`; to settle, trace the type `first` gives back. The lowering would need `.and_then(|x| x.as_deref())`. This blocks the trust.rs move (Rust `literals.first().and_then(|f| f.as_deref())`).
Found: an index read of a `Vec[T?]` is an internal error: `let v: Vec[String?] = ["a", null]` then `let f: String? = v[1]` then `println(f ?? "none")` gives NK1343 "Rustc output: mismatched types. expected enum `Option<_>` found reference `&Option<_>`". It should print `none`: the checker accepted the program (Part I 3.5). Suspected: the emit of an index read into a `T?` lacks the `.clone()` a list read of an owned value gets; check the lowered `let f` line to settle it.
Needs: the fix of the Vec[T?] flattening Found (the first Found line) for the trust.rs item; a decision on how a facade keeps the `LedgerOps` trait the tests import (`use nikaia::testing::contracts::LedgerOps` in about 20 test files) once its impl is Nikaia functions; a decision on how `Checker` (8 lifetimes over `CheckWorld`, plus the `Baton` Deref of a `Box<CheckState>` in check/core.rs) becomes a Nikaia record, before check/core.rs, host.rs and mod.rs can move
Changelog: none
Issue: #4183 holds I1-I13, but its items 2-4 (check/core.rs, host.rs, mod.rs) are one cut, not three: core.rs is the Baton/crossing glue of the Rust `Checker` and moves only with check/mod.rs; LedgerOps is a trait the unchanged tests import by name, so "no test changes" needs a Rust facade trait, and the issue does not say whether that facade counts as glue
Comment: #4183 run 5 wrote trust.rs as Nikaia (`trust.nika`: the trust_* functions, `analyse_in` takes the unit's index instead of ptr::eq; draft on wip/4183-trust 40bb5381), held back by the Vec[T?] read-flattening defect; panics.rs, LedgerOps and check/* not started
Friction: the old-binary lower-std took 5m46s only to report one parse error in a new crates/nikaia .nika; a `nikaia check`-style parse of the one new file first would have cost seconds
Disk freed: 0 (target/nikaia-project-tests 3.4G; / 33G free of 252G; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8

Supervisor: 2026-12-21: accepted (partial); its gaps are filed as #4539 and #4540, queued in this lane, and B1 resumes as #4183 run6 after them.
