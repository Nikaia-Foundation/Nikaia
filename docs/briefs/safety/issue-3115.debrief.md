1. **Most time:** the one build cycle (`lower-std`, build, `lower-std`) plus the grammar test run. My own effort was small: a few turns to find out whether `Text` derefs to `str`. It lives in `crates/unsafe/task-block/src/text.rs`, not in `nikaia-std`.
2. **Looked up:** where `Text` comes from and whether it implements `Deref<Target = str>`. I also checked how `members` keys take values, from the test `grammar_members_key_reads_a_label`. The issue named both emitter functions, so I didn't have to search for files.
3. **Checks:**
   - Run: the probe and `nikaia lower` (this settled the cause), the new test before and after the fix, `--filter grammar` (108 passed), the fixpoint check by md5, and `pre-push`.
   - Partly wasted: a second `cargo build` with md5 checks, run only to confirm the fixpoint. The cycle's `git status` line can't tell whether the second `lower-std` changed anything, because the first `lower-std` already wrote those files.
4. **One change to builder.md:** make the cycle print a checksum of the lowered files after each `lower-std`, so the fixpoint can be read straight off the output.
5. **What the issue lacked:**
   - `knowledge: Lowering | Nikaia's String lowers to task_block::Text, which derefs to str, so &*(x) gives a &str from a label, an owned value or a literal.`
   - `rules-gap: the Done-when names code from #2602 that is not in the tree, so a builder cannot check it; an issue should only name code that is on develop.`
6. `Fact: Lowering | After a cycle, git status of lowered/ cannot show whether the second lower-std moved anything, because the first one already changed those files; compare md5sums from before and after it.`
   `Fact: Core | A change to a compiler .nika can change crates/nikaia-std/src/compiler/nikaia.proofs; it belongs in the same commit.`
7. `Fact: Grammar emitter | A value handed to a rule parameter goes through emit_pattern_call (emit_pattern.nika) and, for members keys and separators, through members_held and emit_members_handed (emit_grammar.nika); check them with nikaia lower FILE and read the rule call in FILE.rs (2026-12-03, commit 9ec250f5).`
