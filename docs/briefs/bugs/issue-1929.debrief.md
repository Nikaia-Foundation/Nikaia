1. **Most turns/time:** the `lower-std` cycle after a `bounds_walk.nika` change re-proves std, about 10 minutes per round. A stale binary that predated HEAD cost me one extra rebuild at the start. Second came diffing all 225 `.bounds` tests between the old and new binary to find what my change moved.
2. **Looked up:** how `BoundsChanged` encodes "only grows" (in `lengths`, not in `falls`, `values` or a changed `parts`). Also what `frame_at_call` and `bounding_rename` do, and where `bounding_by_frame` forgets a frame. The brief could have named those three functions.
3. **Checks run:**
   - useful: the new test with `--both-settings`, plus once on `$NIKAIA_OLD` (it fails there as it should); the `.bounds` diff over all tests (it found the second changed test); the `it` filter `prove` (128 green); `ledgers --check`; `pre-push`; the `lower-std` fixpoint.
   - wasted: one `nikaia run` straight on a file in `tests/compiler/tests` (refused as "not the entry point"); one test edit that drew NK1211 for `?? 0` on a list read.
4. **One change:** builder.md should say that a `bounds_*.nika` change rewrites `crates/nikaia-std/src/compiler/nikaia.proofs` (thousands of lines), and that the file belongs in `Files:`. I had to grep to confirm that.
5. **What the issue lacked:**
   - `wrong I5`: the issue cites sv_simplex lines 883/884, but the site is now at line 2150.
   - `knowledge: Ledger and bounds proofs | D16 can be derived from the frame's `falls` set, with no solver proof at each return; that yields only `len >= old`.`
6. **Traps:**
   - `Fact: Core | nikaia run refuses a file inside tests/compiler/tests ("not the entry point"); copy it into your scratchpad to run it.`
   - `Fact: Ledger and bounds proofs | A change to the bounds walk rewrites crates/nikaia-std/src/compiler/nikaia.proofs during lower-std; the commit must include it.`
7. **For the next builder here:**
   - `Fact: Ledger and bounds proofs | The call frame is applied in bounding_by_frame (bounds_walk.nika); frame_at_call maps the callee's lengths, falls, values and parts onto the call's receiver and arguments; frame_only_grows (2026-12-05, 1520a450) decides D16.`
   - `Fact: Ledger and bounds proofs | To see what a prover change moves, diff check --bounds of every tests/compiler/tests/*.bounds program between $NIKAIA_OLD and target/fast/nikaia; on 2026-12-05 (1520a450) D16 changed only 2 of 225 tests.`
