1. **Most time:** two re-proving `lower-std` cycles of about 12 minutes each. The first one built only half the fix: it missed that `return null` never counted as measured, so `Seek::Unvisited` threw away every length. Reading the code around `Seek::Unvisited` before the first cycle would have saved one cycle.
2. **Looked up:** ADR-prover-found-facts-v1 D4/D9/D10, to learn that a struct result's lengths already existed (#1756), and `bounding_measured`, `bounding_returns_measures`, `bounding_returned` and `bounding_unwrapped` in a 16k-line `bounds_walk.nika`. The brief could have named these functions.
3. **Checks run:** the probe matrix on the old binary (very useful: it showed only the `?? return` shape failing); the `.bounds` diff, old against new, over all 240 tests (cheap, and a good replacement for blessing blind); the package check `--bounds` diff; `ledgers --check` and `--refresh`; clippy; pre-push. Wasted: the first `ledgers --check` piped through `tail -10`, which hid the stale ledger, so it ran again.
4. **One change:** builder.md should say that after a change to the found-returns walk, the probe should include a function that can return null and a callee in another file of the package. Both are silent killers.
5. **The issue:**
   - `wrong I7`: sv_sat 668 was already proved on develop, and the issue presented as unbuilt something #1756 had built for plain struct results.
   - `broke I5`: it had no probe. A three-shape probe (plain, `?? return`, across files) would have shown the real gap at once.
   - `knowledge: Prover | found return facts are gathered from the checked file's items only, so a callee in another file of the package gives none`.
6. **Traps:**
   - `Fact: Prover | the found-lengths walk keeps its result only if every return is in return_measured, so a return the walk skips (as return null was) empties every found length of the function without a word`.
   - `Fact: Prover | check --bounds on a file inside tests/compiler/tests checks the whole project; copy it to the scratchpad to see its own rows`.
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | a change that makes the walk ask questions for nullable results added about 3,250 proved entries to crates/nikaia-std/src/compiler/nikaia.proofs and left packages/logic/nikaia.proofs stale (2026-12-06, 2ade1490a); run ledgers.nika -- --check without a tail filter`.
   - `Fact: Ledger and bounds proofs | check --bounds packages/logic/src/main.nika took 28 s wall at 3857c33ed (2026-12-06); comparing old and new binaries over all 240 tests/compiler/tests/*.bounds programs, one scratch copy each, takes a few minutes and lists every row that moved`.
