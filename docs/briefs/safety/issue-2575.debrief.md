1. **Most turns:** finding my way around `view_changes.nika` (the `VcView` record, `vc_let`, `vc_changes_in`, `vc_refuse_by`). I had to work out where a pointer could act as a view without breaking the copied-number case (a whole-variable pointer that a move must not end). The fmt → lower-std → build cycle also took about 10 minutes, and pre-push with expectations took 5.
2. **Looked up:** I had to find that `path_text(segments, ask.names)` resolves `raw::address` (in `prover_walk.nika`). I also looked up the AST shapes (`Expr::Unsafe(Block, id)`, `MethodCall{receiver, method, …}` in `ast.nika`), and that the spec text for NK2306/NK2307 already existed in Part III 15.1 and the NK table. The brief could have named `view_changes.nika` as the place to build D4/D5.
3. **Checks run:** the probe matrix on the fast binary, the new tests against the old binary, `--filter pointer --both-settings`, `--filter view`, fmt, lower-std fixpoint, pre-push and expectations. Wasted: running `--filter view` while the cycle was rebuilding the binary (its result might not have been from the final build), and the first build before `nikaia fmt`, which forced a second cycle.
4. **One change to builder.md:** "Run `nikaia fmt` on the changed compiler `.nika` before the first lower-std; a formatting change after the build costs a whole extra cycle."
5. **What the issue lacked:**
   - `broke I3`: 11 items over five ADR sections (D4/D5, D6, D8, D10, D11) is more than one run; it should be split per section.
   - `knowledge: Core | a check that follows views of a place lives in view_changes.nika (NK2305), and new place-bound kinds plug in as VcView fields`.
   - `knowledge: Core | nikaia.proofs changes with every lower-std of a changed compiler file and belongs in the commit`.
6. Traps for the next builder:
   - `Fact: Core | nikaia fmt on a compiler .nika after the build changes it again, so lower-std and the build must run once more; format first.`
   - `Fact: Lowering | nikaia.proofs gains and loses lines on lower-std after any compiler .nika change; commit it with the change.`
7. Topic facts:
   - `Fact: Views and pointers | ADR-pointers-v1 D4/D5 are built in crates/nikaia-std/src/compiler/view_changes.nika (vc_pointer_of, vc_refuse_pointer, vc_written_through, vc_pointer_handed), commit 9680be1f, 2026-12-13; NK2307 (D6) and the place-ended case of D4 are not built yet.`
