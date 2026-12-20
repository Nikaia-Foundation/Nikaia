1. **Most cost.** Lowering packages/logic into the compiler, a chicken-and-egg problem. The old binary lowered sv_check into Rust that did not compile, so the fixed compiler would not build. That took three 10–20-minute cycles, including resetting the lowered logic files to HEAD by hand. Next was tracing three keep defects (NK1343 on an arm tail, a keeping method found by bare name, a `?? return`).
2. **Looked up.**
   - That a String field stored from a parameter makes a struct a view struct (`SvRuled<'a>`).
   - That ADR-380 NK1300 refuses the build on an unproved assert.
   - Which compiler files are not fmt-clean at HEAD.
   - That the `lowered_digest_names_its_set` test forces the compiler fix and the package change into one commit.
3. **Checks.**
   - Useful: small probes p5–p8, the tests/compiler filters, the logic package test, pre-push.
   - Wasted:
     - a first `?? return` fix, built and then backed out;
     - the 3-commit plan, which pre-push's digest test undid;
     - one cycle that rebuilt with a broken lowered sv_check.rs.
4. **Change:** builder.md should say that a change in a package lowered into the compiler (packages/logic) needs its lowered files reset to HEAD before the first build. It should also say that the lowered digest ties every lowered file into one commit.
5. **What the issue lacked.**
   - `rules-gap`: item 3 ordered asserts that the prover cannot read (String equality, bool functions over structs and lists), and NK1300 refuses the build. No rule asks an issue to probe `--asserts` first.
   - `knowledge: Lowering | packages/logic is lowered into the compiler, so an unproved assert or a rustc error there breaks cargo build of nikaia itself.`
6. **Traps for the next builder.**
   - `Fact: Lowering | When a package lowered into the compiler changes, reset its lowered .rs files to HEAD, build, then lower-std and build again: the old binary may write Rust the new compiler would not.`
   - `Fact: Lowering | LOWERED_DIGEST covers every lowered file, so a compiler fix and the package change it lowers must be one commit, or pre-push's lowered_digest_names_its_set goes red.`
   - `Fact: Core | A struct whose String field is stored from a parameter becomes a view struct, and three keep defects (a return inside ??, a returned let mut text, moving a field out of a kept local) then draw NK1343; clone the field to own it.`
7. **Work area: Ledger and bounds proofs.**
   - `Fact: Ledger and bounds proofs | nikaia check --asserts packages/logic/src/main.nika on the sv_sound draft (2026-12-20, after c99f881d): 43 of 43 asserts NK1300; 28 are String equality, the rest are not whole numbers or not comparisons of whole numbers.`
