1. **Most cost:** the lowering in `emit_grammar.nika`: value types that differ per field, options, and probes of every call shape. After that, waiting: a warnings loop I stopped, and a second full cycle for `WALK_VERSION`. My context was compacted mid-run, so the early part is from my summary.
2. **Looked up:** which files walk `Pattern::Members` (15 `.nika` files plus the Rust bootstrap parser), the `WALK_VERSION` rule, and how `--bless` treats a refusal.
3. **Checks:** `lower-std` fixpoint, build, fmt, clippy (twice), 200 `grammar` tests in both settings, `packages/toml`, warnings census, unproved (twice), pre-push (twice).
   - **Wasted:** the per-file warnings loop, `units::parser` and `nikaia-compiler --lib` (0 tests each), a `--bless` that wrote no `.stderr`, and probes through `probe.nika` with paths outside the repository.
4. **One change:** builder.md should say "a change to a `bounds_*.nika` raises `WALK_VERSION` before the first cycle"; that would have saved a full cycle and the repeated tests.
5. **Issue lacked:**
   - `rules-gap`: that the new tree shape touches a file of the bounds walk, so `WALK_VERSION` must rise.
   - `knowledge: Lowering | A rule with neither values nor options is absent from walk.grammar_values, so a call Name() of it is lowered as the bare name.`
   - My report says `Issue: complete`, which leaves out the first point.
6. **Traps:**
   - `Fact: Core | scripts/warnings.nika runs the whole census for any compiler file, so name all changed files in one call, never in a loop.`
   - `Fact: Core | scripts/probe.nika --file takes only a relative path below the repository; for a scratchpad file use nikaia run FILE.`
   - `Fact: Core | cargo test units::parser and nikaia-compiler --lib hold no tests (2026-12-27, 5b27c2f4).`
7. **Same area** (no topic section named that I recall; I worked in grammars):
   - `Fact: Grammars | A change to Pattern::Members touches ast, parser_grammar, check_grammar, check_tree, grammar_types, grammar_packages, emit_grammar, emit_pattern, bounds_derived, comptime_tree, constructs, ledger_items, node_numbers, one_variant and recursion_depth (.nika), and crates/nikaia/src/parser/mod.rs.`
   - `Fact: Grammars | nikaia test --both-settings --project tests/compiler --filter grammar ran 200 tests, all green (2026-12-27, 5b27c2f4).`
