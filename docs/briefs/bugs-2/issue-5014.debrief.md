1. **Most time:** the `lower-std` and build cycles. Two were wasted: `roots.insert(VALUE_FN)` drew NK1102, and the Rust call passed `&str` where a lowered `String` parameter is `Text`. Pre-push took up to 11 minutes and the four test filters most of 13.
2. **Looked up:** the ordinary run's reach pass in `comptime_tree.nika` (`comptime_reach_kept`, `ComptimePiece`), `Parsed::keeping` in `crates/nikaia/src/parser/mod.rs`, and the `Pattern` and `GrammarDef` types in `ast.nika`.
3. **Checks:** the issue's probe plus a 14-program matrix, `test --known`, four `--both-settings` filters, 71 `it` tests, unproved, clippy, `lower-std` and pre-push. Wasted: one cycle started while `cargo check` already showed an error, and a foreground `warnings.nika` run that hit the 120 s limit. My second known defect was committed with a missing `sync`, because the old compiler stopped at an earlier error.
4. **One change:** `builder.md` should put `cargo check --profile fast -p nikaia` between the first `lower-std` and the build, and stop the cycle script at the first error.
5. **Issue lacked:**
   - `knowledge: Lowering and lower-std | An ordinary comptime run keeps only what its value reaches (comptime_reach_kept, #3715), and since #5014 a grammar run does too (comptime_reach_of_grammar).`
   - Otherwise `complete`: the probe reproduced and the suspected cause was right.
6. **Traps:**
   - Fact: Lowering and lower-std | A by-value `String` parameter of a lowered compiler function is `Text` in Rust, so a Rust caller passes `text.into()`, not `&str`.
   - Fact: Lowering and lower-std | A `comptime` of type `ref String` put into a `BTreeSet[String]` that is then lent to a function needs `.clone()`, or it draws NK1102.
   - Fact: Probes | A known defect that stops at its first error hides slips later in the program, so run its other parts alone, without the defect, before committing it.
   - Fact: Scripts | `scripts/warnings.nika` on a changed compiler `.nika` can pass the 120 s tool timeout, so run it in the background.
7. **Next builder, build-time runs:**
   - Fact: Build-time runs | Key files: `crates/nikaia-compiler/src/comptime_tree.nika` (reach, sub-program), `grammar_run.nika` beside it, and the hosts `crates/nikaia/src/grammar_run.rs` and `comptime_run.rs`.
   - Fact: Build-time runs | Tests: `nikaia test --both-settings --filter` with `comptime` (66 tests), `build_time` (16), `dsl` (8) and `grammar` (193), all green on 2026-12-26 on the tree committed as b30369d0.
   - Fact: Build-time runs | Still failing on 2026-12-26 at b30369d0: a function a run calls that holds a computed `comptime`, and a grammar action's function that reads an item `comptime`.
