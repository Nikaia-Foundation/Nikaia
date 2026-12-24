1. **Time:** the self-lowering cycles. There were five, one of them failing on a name clash, at about 10 minutes each. Three came from guards that did not prove, one from raising `WALK_VERSION`.
2. **Lookups:** that the walk loses a list's length inside nested loops, so an inline guard does not prove the read; that `walk-version` asks for a raise even for a change that alters no question; and that `bounding_mark` was already taken.
3. **Checks:** the ratchet, fmt, clippy, pre-push, the #4576 test and `--filter bounds` were all useful. The `cargo build` after the last cycle was a no-op. Pre-push's `area-tests` overlapped my `bounds` run.
4. **Best change:** give the QA task one line: "For an unproved ratchet, list the sites with `nikaia check .../assets.nika --unproved-checks=error`, and where an inline guard does not prove in a loop, move the read into a helper function; raise `WALK_VERSION` in the first cycle."
5. **Issue lacked:**
   - `knowledge: Ledger and bounds proofs | A guard written inline in a nested loop did not prove the read after it, while the same guard in a helper function did.`
   - `knowledge: Ledger and bounds proofs | A closure that reads a captured list is unproved; use a helper function or `get`.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | Raise WALK_VERSION in the same cycle as any edit to a bounds_*.nika file, or pre-push costs one more re-proving lower-std.`
   - `Fact: Ledger and bounds proofs | Grep bounds_walk.nika for a new helper's name before building: it has over 11,000 lines, and bounding_mark is already taken.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | Measure: nikaia run scripts/unproved.nika -- --check; sites: nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error (about 2 min 14 s, 2026-12-24, HEAD d40334ab3b).`
   - `Fact: Ledger and bounds proofs | crates/nikaia-compiler/src: index 985, overflow 1005, division 3, pub-field 0 (2026-12-24, f4a265a197).`
