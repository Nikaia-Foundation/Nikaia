1. **Most turns:** finding where D17 stops. I first put `owned_literal_lets` under the `given[at].still` guard, but a name bound to a literal is `lasting`, not `still`, so that cost a whole lower-std/build cycle. Last came the clash with #2821's pinned NK1102 test, found only in the touched-test run.
2. **Looked up:** ADR-282 D12/D13/D17/D25/D29/D31, the `Kinds` fields (`lasting` vs `still`), the unseen-callee branch of `call_kinds` in `text_tiers.nika`, and that #2821's commit 840fd710e had already turned the rustc error into NK1102.
3. **Checks:** old-binary probes; lower-std, build and fixpoint; `it text_tiers::`; tests/compiler `tier_`, `text_tier`, `literal`; clippy, fmt, pre-push, commit dry-run. Wasted: one cycle on the wrong guard, and one pre-push run without the ledger files staged.
4. **Change:** when an issue's probe was written before a later commit touched the same shape, the brief should name that commit and its test (`git log -S` on the error text), so a conflicting pinned test shows up before building.
5. **What the issue lacked:**
   - `wrong I7`: the cause was marked "suspected: tools lowering", but plain two-file user packages fail too. The cause is D17 not reaching another file's function in `text_tiers.nika` `call_kinds`.
   - `broke I5`: the expected behaviour (build vs refuse) was not stated against ADR-282 D17/D25, and #2821 had pinned the opposite.
   - `knowledge: Lowering | the tier pass runs per file; another file's function is seen only through BesideFields, so file-crossing text rules go in the unseen-callee branch.`
6. Traps for the next builder:
   - `Fact: Core | Changing which lets are owned in text_tiers.nika re-lowers several tools files (bounds_proven, check_texts, render); list them all in Files:.`
   - `Fact: Core | When pre-push says derived is red for new tests/compiler/src files, stage nikaia.contracts/.derived/.lock/.proofs with them.`
   - `Fact: Lowering | In text_tiers.nika a name bound to a literal is Kinds.lasting, not still; owned_literal_lets is what declares it String.`
7. `Fact: none` (no topic section named; nothing measured).
