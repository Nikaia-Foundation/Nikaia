1. **Most time:** three lowering defects (NK1343) that the walk's own shape met: five build cycles of 5 to 10 minutes, most of the run. Next were two pre-push runs, the timed one 11 minutes.
2. **Looked up:** how a ledger key is made (`tether_function_key`), operator texts (`binary_word`, `repeat_suffix`), `parsed_span_of`, `InternerContext`, and what `Select`'s and `Async`'s unnamed fields mean. The named facts sections were not in the prompt, so I read them from the file.
3. **Checks:** six std tests, three new programs on the old and new compiler, 387 neighbours, clippy, pre-push twice, and the walk over 5,166 files. Wasted: the first two `lower-std` runs and a build on the unfixed compiler, and one cycle lost to a lifetime name used twice (`'w0`).
4. **One change:** builder.md should say to probe a new file's main shape (a struct with two `ref` fields passed `mut`, calling its own method) as a small program before writing 1,000 lines.
5. **Issue:**
   - `wrong I7`: the listed inputs cannot give a name; the interner is missing.
   - `rules-gap`: the issue did not say how methods and rule actions are named in `functions`, nor whether a `Fn` node carries its own index.
   - `rules-gap`: the order of children (declared or written) was open.
   - `knowledge: Grammar | The parser replaces a rule that takes a type by one copy per type, so the written rule is not in the parsed tree.`
6. **Traps:**
   - `Fact: Lowering and lower-std | When new compiler code needs an emitter fix, move the new .nika aside, build the fix with $NIKAIA_OLD, then lower the new file with the fixed binary.`
   - `Fact: Checker and views | A method taking a struct of views mut is refused with NK2302 where a free function is accepted (2026-12-24).`
   - `Fact: Syntax gaps of tools/*.nika | Spanned::new is NK1149 in Nikaia code; write Spanned::documented(node, span, null) or the literal.`
7. **Same area:**
   - `Fact: Syntax tree output | The walk is crates/nikaia-compiler/src/check_tree.nika; test it with nikaia test --std --filter "tree is one".`
   - `Fact: Syntax tree output | The output is about 184 bytes a node, 1,888,643 nodes for 5,008 files in 14.6 s with a throwaway example that also checked for missing expressions (2026-12-24, before ebb752642f).`
   - `Fact: Syntax tree output | A statement's span runs on to the next token, and a callee such as println has no span (2026-12-24, ebb752642f).`
