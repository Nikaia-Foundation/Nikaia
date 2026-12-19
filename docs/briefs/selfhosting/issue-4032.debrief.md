1. **Most cost:** getting the four tool files past `check`. That meant many rounds of view/own fixes (NK1104/NK1102/NK1185 → `.clone()` or `keep`), NK1337 on `use` paths, `if … else match`, and a `for` used as a match-arm body. On top of that came about 10 turns on the NK1343 crash: `check` passed and only `run` failed.
2. **Looked up:** how a package files share one namespace and `use parser_generator`, plus the `[allow.packages.X]` table (NK1309). Also the port's model types (Rule, RuleVariant, ModelPattern, Tok) and the ADR-grammar-syntax-v1 D-numbers for span, here, intern and doc rules. Finally, how an existing test copies a package into `fs::scratch()` and runs it.
3. **Checks:** `check` and `run` on the tool, `--compare` repeated, the new test with `--both-settings` and `--bless`, `fmt`, and pre-push twice. The first pre-push was wasted on stale ledgers: I had run `fmt` without `nikaia build` afterwards. Testing the minimal crash probe with `check` instead of `run` was also wasted.
4. **One change:** builder.md should say that a new package needs `nikaia build` after `fmt` and before pre-push, and that `check` does not run rustc, so a lowering crash (NK1343) only shows on `run` or `build`.
5. **What the issue lacked:**
   - `wrong I5`: "124 rules" is 139 today, and 6 of the hand rules are outdated against the Rust block.
   - `rules-gap`: the issue did not say whether item 2's test should run the tool through a scratch copy or as its own project.
   - `knowledge: Core | a test that runs a tools/ package copies it into fs::scratch() and rewrites its path dependencies to absolute ones`.
6. Traps for the next builder:
   - `Fact: Core | nikaia check accepts code the lowering then breaks on (NK1343), so a new package is run once, not only checked.`
   - `Fact: Core | after nikaia fmt of a package's .nika, run nikaia build in the package, or pre-push refuses the stale nikaia.derived hashes.`
   - `Fact: Slices | a struct built from a non-keep String param becomes a view struct; returning it inside a tuple that a loop destructures crashes the build (NK1343 .hold on i64), and keep on the param avoids it.`
7. Notes for the same work area:
   - `Fact: Grammar move | tools/grammar_move: `--compare crates/nikaia-compiler/src/parser_grammar.nika crates/nikaia/src/parser/mod.rs` gave 95 the same, 16 differing, 28 hand-only, of 139 hand rules (2026-12-19, 839324fb).`
   - `Fact: Grammar move | a full run writes about 1580 lines with about 53 untranslated actions; the most common kinds are parser-state calls (15), let [a, b] (8) and unwrap_or_default of tuples (8) (2026-12-19, 839324fb).`
