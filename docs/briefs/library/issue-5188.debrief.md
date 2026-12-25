1. **Most time:** waiting on background runs: two build cycles, clippy (10.5 min), and pre-push with 1146 expectation tests. The first cycle was lost to one refusal, NK1131 on `.map(fn(r) { r.name })`.
2. **Looked up:** how a rule that takes types is copied (`grammar_types.nika`), who fills `GrammarTypesPackage` in `crates/nikaia/src/parser/mod.rs`, and how the fix for #5125 records its refusal (`dsl_refused`). The brief could have named that commit and these files.
3. **Checks:**
   - Run: the 24-call test program, `test --known`, 191 program tests, 110 `it` tests, clippy, fmt, `lower-std`, pre-push.
   - Wasted: the first cycle's cargo build and second `lower-std`, which ran although the first `lower-std` had already refused. I could have run that `lower-std` alone first, as the facts say.
4. **One change:** make the cycle command in `builder.md` stop when the first `lower-std` prints a refusal, instead of going on to the build.
5. **Issue lacked:**
   - `wrong I7`: it suspected `emit_core_grammar_entry`, which only words the name it is handed; `grammar_types_asked_of` makes the copy's name.
   - `broke I7`: the cause's other forms were not named: a package's grammar (NK1117), no brackets (NK1171, NK1245), and a `dsl` block.
6. **Traps:**
   - Fact: Lowering and lower-std | A lambda that hands back a struct-typed or `Symbol` field of a lent item, `.map(fn(r) { r.name })`, is NK1131; write `r.name.clone()`.
   - Fact: Lowering and lower-std | A new field on `GrammarDef` or `GrammarRule` is also filled in the Rust grammar of `crates/nikaia/src/parser/mod.rs`, in `parser_grammar.nika` and in `node_numbers.nika`.
7. **Same work area:**
   - Fact: Grammar rules that take types | `grammar_types.nika` rewrites calls to copies before the check, so the checker sees the written names of non-entry rules only in `GrammarDef.closed` (7b6e1a30, 2026-12-25).
   - Fact: Grammar rules that take types | `complete_again` in `crates/nikaia/src/parser/mod.rs` copies `GrammarTypesPackage` field by field, so a new field that the call walk reads must be added there.
   - Fact: Grammar rules that take types | `nikaia test --both-settings --project tests/compiler` with the filters `grammar`, `dsl`, `no_entry`, `private_generic` and five others ran 191 tests, all green (2026-12-25, 7b6e1a30).
