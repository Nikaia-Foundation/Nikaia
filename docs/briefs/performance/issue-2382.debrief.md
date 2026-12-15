1. **Most cost:** build cycles. Each `.nika` change in `packages/logic` re-lowers std and rebuilds (about 10+ minutes with the fixpoint). Two cycles were wasted: one was killed by a driver interruption, and one tried `items` by value, which was then refused (NK1102).
2. **Looked up:**
   - `Vec(capacity:)` and `String(capacity:)` exist; `reserve` does not.
   - `values_mut`/`iter_mut` on maps are refused (NK1307).
   - `binary_search` needs a proven `is_sorted()`, and the proof is lost after `dedup` or across a call.
   - `TermArena::at` clones the node; `arena.nodes[id]` is a view.
   - `sha256_hex` takes `&[u8]`, and String has no `as_bytes`.
3. **Checks:** run each round: callgrind with my per-caller allocator script, `cmp` of the check output against the baseline, the logic package tests, clippy, and pre-push. Wasted: the logic tests on the old binary, and the cycle over the refused `items` change. A 3-line probe would have caught that refusal first.
4. **One change:** builder.md should say that a change in `packages/*` rewrites `nikaia.contracts`, `.derived`, `.lock` and `.proofs`, and that they go into the same commit. Also that a signature change re-lowers its callers in other files, e.g. `logic_alethe.rs`.
5. **Issue gaps:**
   - `rules-gap`: *Done when* asks for "allocator Ir at most half" without saying whether switching the allocator (a Rust dependency, a decision) is in scope. Site-by-site work reaches about a third.
   - `broke I5`: the 50 % target came with no reference run showing that it can be reached. The flat tail (no site over 1.3 % below the top 16) makes it unlikely.
   - `knowledge: Core | measuring allocator cost per call site needs a callgrind caller breakdown of malloc/free/realloc; a script for it in scripts/ would save the first turns.`
6. Traps for the next builder:
   - `Fact: Slices | a for loop over an owned Vec[T] yields views, so passing the element to a by-value parameter draws NK1102; take the parameter by ref and clone the leaf.`
   - `Fact: Lowering | a .bytes().collect() passed to a &[u8] parameter lowers to a full Vec<u8> copy; String has no as_bytes view.`
   - `Fact: Core | after changing a packages/logic signature, commit the package's nikaia.contracts/.derived/.lock/.proofs and the callers' lowered files with it.`
