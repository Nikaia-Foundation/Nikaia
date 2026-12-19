1. **Most cost:** working out where a unit gets parsed, checked and emitted. It took about 20 turns to trace that `project.rs`, `check/mod.rs` `walked`, `emit/mod.rs` and the parser are all Rust, and so that D9 needs new Rust.
2. **Looked up:** the same-package copy path (check_core_value_copies, check_program_value_copies), the ledger files and the Rust unit pipeline. The brief could have said that D9's consumer-side copy needs the unit pipeline, and that the pipeline is Rust.
3. **Checks:** one run of the #4135 probe on `$NIKAIA_OLD` (a two-package scratch project). It was not wasted. I did no build, no `lower-std` and no tests.
4. **Change that would have saved most:** when the supervisor decides something like D9, it should also answer "Rust or Nikaia?" and say which pipeline files it touches. Then a builder would not discover a block under the "no new Rust" rule only after exploring.
5. **What the issue lacked:**
   - `rules-gap`: item 2 was filed `ready` although building it needs new Rust in the parse/check/emit pipeline. No rule asks an issue to check its items against CLAUDE.md's no-new-Rust rule.
   - `broke I5`: Done when names `regex::Dfa`, which does not exist yet.
   - `knowledge: Core | parsing, the per-file check world (CheckWorld) and the unit emitter are Rust (parser/mod.rs, check/mod.rs walked, emit/mod.rs); a feature that adds a unit to a package needs Rust.`
6. **Traps:**
   - `Fact: Core | parser_grammar.nika is not called yet; Nikaia code cannot parse source text, so any feature that re-parses carried source needs the Rust parser.`
7. **Work area:**
   - `Fact: Value copies | copies across packages fail with NK1343 "cannot find function thrice in crate lib" (2026-12-19, 16272647c); the same-file guards in check_core_call.nika are at lines 1914, 1919, 1929 and 1958, and line 1924 is the library branch (check_core_known_arguments).`
   - `Fact: Value copies | the copy walk and emit read only world.here.items (check_program_value_copies), so a copy from another package needs a CheckWorld whose here holds the library's body, and check/mod.rs walked (Rust) builds that world.`
