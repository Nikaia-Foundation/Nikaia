1. **Cost:** three `lower-std`/build cycles at 10-20 minutes each. The second and third came from finding `HashMap` late, then from my guard breaking `collections::HashSet()`. The 543 `it` tests took another 637 s.
2. **Looked up:** the earlier fixes for `Box`, `Result` and `Option` (#1638, #1798, #1846), `prelude_taken`/`rust_option` in `emit_state.nika`, and ADR-313 D1 (the prelude list).
3. **Checks:** build, fixpoint, three new tests, about 230 mutated programs, clippy, `it` modules and pre-push. Wasted: the first `it` run (one missed `PartialOrd` assertion), six grammar probes with a wrong `dec` form, and mutation runs without stdin.
4. **One change:** have the brief order a name matrix on the old binary first (existing tests plus a struct per Rust name). I ran it only after the first build; run earlier, it would have put `HashMap` in the first cycle.
5. **Issue lacked:**
   - `broke I5`: "check the other std names" had no list and no probe, and *Done when* named only `Pin` and `Arc`, which already worked.
   - `knowledge: Lowering | The grammar macro's bare names come from winnow-grammar's codegen, not from emit_grammar.nika.`
6. **Traps:**
   - Fact: Lowering | `EmitState::path` gets a module-qualified constructor with its module already stripped, so a rule for a program's own type name there also hits `collections::HashMap()`; use `module_constructor`.
   - Fact: Lowering | Write Rust's names in emitted text as `::core::...` or `::std::...`; derive lists may stay bare, since a program's type does not shadow a derive macro.
   - Fact: Probes | To test name collisions, append `struct NAME { zz: i64, }` to existing test programs and compare stdout, feeding each its `.stdin`.
   - Fact: Lowering | Respelling an emitted name also breaks text comparisons in the emitter (`starts_with("impl Fn(")`) and assertions in `function_types.rs`, `std_bounds.rs` and `foreign_pointers.rs`.
7. **Same area next:**
   - Fact: Names in the lowered Rust | Key files are `emit_state.nika` (`rust_option`, `rust_result`), `emit_tables.nika` (`emit_tables_prelude_taken`), `emit_exprs.nika` (`bare_map_name`) and `emit_below.nika` (`path`, `module_constructor`).
   - Fact: Names in the lowered Rust | Respelling about 120 emitter lines changed 264 files in all, with 2522 insertions and 2192 deletions (2026-12-22, 1b25d585).
