1. **Cost:** reading the winnow-grammar engine (guard, `not`, `merge`, `record`) to find a form that needs no engine change took the most turns. The most waiting was pre-push (over 10 min, its warnings census re-lowers the toolchain) and a 6-minute build of the unfixed HEAD because the binary I was given was stale.
2. **Looked up:** how a failed `if(..)`, `peek` and `not` report errors; where `emit_members_rules` writes the guard; that `$NIKAIA_OLD` was not a build of HEAD.
3. **Checks:** probe matrix old/new, known test, `grammar_` (170, both settings), registry_index, toml, logic, clippy, fmt, pre-push, callgrind. Wasted: the first probes on the stale binary (repeated), the first callgrind pair (repeated with isolated caches, as I suspected reuse), one clippy run whose result my `head` cut off, and the logic package if nothing there reads a wrong value.
4. **One change:** the driver should build HEAD before setting `NIKAIA_OLD`, or refuse when `git diff` of `crates/` since the binary's commit is not empty. My own check, for commits newer than the binary, wrongly passed.
5. **Issue:** `complete`; its suspected cause was right.
   - `knowledge: Lowering | A failed grammar if(..) names its condition as expected; not(if(..)) with the condition negated names nothing.`
6. **Traps:**
   - `Fact: Core | target/fast/nikaia and $NIKAIA_OLD can predate a merge although the path carries HEAD's hash; NK1343 in every tests/compiler program is a sign of it, so build HEAD before trusting a probe.`
   - `Fact: Lowering | An alternation whose first arm fails in a not(..) or peek(..) yields an error that repetitions and optionals do not record, so the real expectation is lost unless a cut (=>) stands before it.`
   - `Fact: Core | pre-push with a staged compiler .nika runs over 10 minutes (warnings census), so start it in the background.`
7. **Work area:**
   - `Fact: Grammars | members[S] is written by emit_members_rules in crates/nikaia-compiler/src/emit_grammar.nika; a change there also changes lowered/toml.rs, so build twice; test with nikaia test --filter grammar_ in tests/compiler and nikaia test in packages/toml.`
   - `Fact: Grammars | Reading 2000 [[v]] tables of 8 fields through toml::read, the whole program built with --release, costs 46,597,374 instructions (callgrind, 2026-12-25, ed8302d6), the same as before the fix.`
