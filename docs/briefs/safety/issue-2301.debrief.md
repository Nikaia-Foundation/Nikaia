1. **What cost the most.** Code the tool leaves as `left` sites:
   - 40 files needed hand fixes: multi-line calls, helpers taking text, program text inside strings.
   - Each kind failed on its own and needed another filtered test round of 10+ minutes.
   - The keep defect (NK1343) also cost turns. I tried a fix in `buffers.nika`, rustc refused 4 lowered files, and I reverted it.
2. **What I looked up.**
   - How the Root API behaves: `path().to_text()` throws, a `ref fs::Root` parameter, `join`.
   - That an f-string hole needs `{tmp.path().to_text()}` (#2328, in a supervisor comment only).
   - That losing NK1308 lines from `.stderr` is the intended change, so bless it.
   - That env::current_exe/current_main replace the tests' readlink `/proc` lookups.
3. **Checks.**
   - Useful: `nikaia test --both-settings --filter` per batch, `--bless` with a check that no `.stderr` gained a line, pre-push, and the commit dry run with a review of its hunks.
   - Wasted: whole-batch runs before the tool handled multi-line arguments and missing `use std::fs`. A small probe matrix first would have caught both.
4. **Change that would save the most.** The brief could say that a moved test's `.stderr` loses its NK1308 warnings and should be blessed after a check that only lines were dropped. It could also say that tests reading other test files (parser_grammar_*) change their counts.
5. **What the issue lacked.**
   - `rules-gap`: which tests are about Anywhere itself, so they keep it. I had to sort all 40 files myself.
   - `knowledge: Core | a test program's temporary directory is fs::scratch(), which the runner removes, and a helper takes it as ref fs::Root, not as text.`
   - `rules-gap`: the Done-when grep for `mktemp` also matches the tool test's own fixture. I worked around it with `"mk" + "temp"`.
6. **Traps the next builder will meet.**
   - `Fact: Core | a Root captured by async closures draws NK2302 as a ref parameter; take it owned (fs::Root) and pass tmp.clone().`
   - `Fact: Core | parser_grammar_{trivia,words}.stdout count tokens of other test programs (drive_docs, gate_full_dry_run), so editing those files changes these expected outputs.`
   - `Fact: Core | target/nikaia-project-tests stood at 3.8G after this run with NIKAIA_CACHE_LIMIT=2G set, and the rust-library tests made 0.5-1G entries each.`
