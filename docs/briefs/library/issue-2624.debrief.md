1. **Cost:** waiting on builds, not searching. The worktree with the new winnow-grammar revision took about 25 minutes to build cold (three `lower-std`, two builds), its tests about 19 more, and pre-push's `expectations` most of 10. The interrupted first run also meant some re-reading.
2. **Looked up:** ADR-grammar-syntax-v1 D14 (guard wording), winnow-grammar's ADR 15 and `cut_stash`, that `/home/user/winnow-grammar` is a ready clone, and how #2625 cleared `furthest`.
3. **Checks:** winnow-grammar's suite, edges, clippy and doc; on Nikaia the grammar, stream and package tests, clippy, `lower-std` and pre-push. Wasted: the first `lower-std` with the old binary (it changed nothing in the worktree), and the `fmt` of `emit_grammar.nika`, whose unrelated hunks I had to drop. `crates/nikaia/tests/it` was not run.
4. **One change:** `builder.md` should give a recipe for work behind an unmerged pin: worktree, `file://` pin, `NIKAIA_SYSROOT`, and where the waiting commit goes.
5. **Issue lacked:**
   - `broke I6`: item 2 contradicts ADR-grammar-syntax-v1 D14 and does not name it.
   - `wrong I7`: clearing the records in the emitter covers only the in-memory parse; a stream keeps earlier steps' records outside the context.
   - `rules-gap`: a fix in an external repository should say what "done" means before the owner's merge.
   - `knowledge: Grammar | A guard without a text is named by its condition as written (ADR-grammar-syntax-v1 D14); write if(cond, "a digit") for a name.`
6. **Traps:**
   - `Fact: Grammar | To test an unmerged winnow-grammar commit, use a git worktree whose two Cargo.toml pins name file:///home/user/winnow-grammar and the commit, never the shared checkout.`
   - `Fact: Lowering | In a second worktree, set NIKAIA_SYSROOT to its crates/ for a lower-std by another checkout's binary: without it the worktree's lowered files stayed unchanged (cause suspected, the sysroot built into the binary).`
7. **Next builder:**
   - `Fact: Grammar | Which error wins is decided in winnow-grammar-rt/src/error.rs (merge), winnow_grammar.rs (best, best_after_cut) and rt/stream.rs (settle, end_attempt); Nikaia's side is emit_members_rules and emit_failing_action in emit_grammar.nika.`
   - `Fact: Grammar | Compare a stream's error offset with the parse in memory using several items in one window: the slice entry gave 19 for 10 on f148143 (2026-12-24), fixed in winnow-grammar pull request 96, commit 3501ea4.`
