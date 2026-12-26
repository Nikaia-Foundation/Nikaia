1. **Most cost:** the NK1343 lowering defect (a struct with two views handed on `mut`, then returned). It took about half the turns: reducing it, reading `emit_function.nika`, then finding that the fault was in the inferred `returns` in `views.nika`. It also forced two extra build cycles, because the fix had to be in the binary before `check_tree.nika` could build.
2. **Looked up:** where trees exist before the text tiers (`Parsing::units` in `modules.rs`), how `--walk` reaches the host, how `returns` is inferred, and how to run the compiler's own `test` blocks.
3. **Checks:** four build cycles, `check_`/`view`/`walk`/`lower_std` programs, Rust units, std tests, clippy, and pre-push twice. Wasted: one cycle that rebuilt with the old binary's lowering, `cargo test -p nikaia-compiler --lib` (runs 0 tests), and one unit run whose summary my grep cut off.
4. **One change:** builder.md should say that a lowering fix our own `.nika` needs is built and committed first, with the dependent files set aside.
5. **Issue lacked:**
   - `broke I11`: "Not to change: what `--walk` prints" contradicts item 2, which replaces its function list.
   - `rules-gap`: it did not say what `fn` is for a guard in a rule's pattern, or whether two actions of one rule are one function.
   - `knowledge: Core | The tree before the text tiers exists only in Parsing::units (modules.rs), between complete_packages and refine_package.`
6. **Traps:**
   - Fact: Core | The `test` blocks in `crates/nikaia-compiler/src/*.nika` run with `nikaia test --std --filter NAME`; `cargo test -p nikaia-compiler --lib` runs none of them.
   - Fact: Moving Rust into Nikaia | When a compiler `.nika` needs a lowering fix made in the same run, build and commit the fix alone first, since the old binary writes the lowered file that rustc refuses.
   - Fact: Traps already met | One lifetime or several for a returned struct of views follows the contract's `returns`, inferred by the `rsrc_*` functions in `views.nika`, so look there before `emit_split_lifetimes`.
7. **Next builder in this area:**
   - Fact: Syntax tree and walk output | `check_tree.nika` writes the tree and owns the function list (`CheckTreeFunctions`), `check_steps.nika` writes the walk, and `project_lower.nika` prints both.
   - Fact: Syntax tree and walk output | `nikaia test --project tests/compiler --filter check_` covers both documents (34 passed at both settings, 2026-12-25, b263da87).
   - Fact: Syntax tree and walk output | For `lower-std --tree` (ADR-check-tree-v1 D8), split `check_tree_document`, which holds every entry at once, as `check_steps_opening` and `check_steps_closing` do for the walk.
