1. **Most turns:** about 10, after the fix was built. The new test still printed `checked`. Plain `check --bounds` takes a walk the user cache kept under the same `WALK_VERSION` major; `--bounds-trace` walks afresh. Before that, single-file probes did not reproduce the bug, because #3684 had already fixed that path. Only a two-file package showed it.
2. **Looked up myself:**
   - The cross-file scan `fields_item`/`fields_mark` in `bounds_frame.nika`, which feeds the `lost` set of `rules_candidates`.
   - The walk cache key in `crates/nikaia/src/bounds.rs` (`walk_key_asked`).
   - The rule for raising `WALK_VERSION` x or y.
3. **Checks run:** the lower-std/build fixpoint, the new test under `--both-settings` (failed on `$NIKAIA_OLD`), `--filter a_found_` (26 passed), the logic package tests (62 passed), pre-push and `cargo fmt`. Wasted: three single-file probes and several runs of the test before the cache was understood. The logic test run also rewrote `packages/logic/nikaia.proofs`, which I restored rather than committed.
4. **One change:** builder.md should say that a bounds probe shows a fix only with `--bounds-trace` or `NIKAIA_FRESH_WALKS=1`. Without either, a kept walk can hide it.
5. **What the issue lacked:**
   - `wrong I7`: the drop came from `sv_smt.nika`'s `s.head` writes through `mut s: SvSmt[T]`, not from backjump's `self.head = start`.
   - `broke I5`: the probe line 386 had moved to 391.
   - `knowledge: Ledger and bounds proofs | a field written in another file of the package through an untyped base drops that field's found rules in every type (BoundsBeside.changed, #1755).`
6. **Traps:**
   - Fact: Ledger and bounds proofs | `check --bounds` without a trace takes a walk the user cache kept under the same WALK_VERSION major, so a fix that only proves more shows only with `--bounds-trace` or `NIKAIA_FRESH_WALKS=1`; a test of it must use one of them.
   - Fact: Ledger and bounds proofs | `nikaia test --project packages/logic` rewrites `packages/logic/nikaia.proofs` (and a `--bounds-trace` run adds `trace` lines to it); it is not part of a fix's commit.
   - Fact: Ledger and bounds proofs | a defect in the found rules across files reproduces only in a package of two or more files; single-file probes take the `rules_typed` path.
7. **Next builder in this area:**
   - Fact: Ledger and bounds proofs | key files: `crates/nikaia-compiler/src/bounds_frame.nika` (`fields_item`, `fields_mark`), `bounds_rules.nika` (`rules_candidates`, the `lost` set), `bounds_proven.nika` (`WALK_VERSION`), `crates/nikaia/src/bounds.rs` (`walk_key_asked`).
   - Fact: Ledger and bounds proofs | measure with `nikaia check --bounds --bounds-trace sv_sat.nika:391 packages/logic/src/sv_sat.nika`, which lists `SvSat: floor head` and proved (2026-12-16, commit 08fbf15e).
