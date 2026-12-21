1. **What cost the most turns:** designing the generic host trait (`ModulesProgramHost[P: EmitHolesHost]` with a `ref P` hand-through) and probing it before I wrote the code. After that came one failed `lower-std` (NK1102: `u32::min` needs a `u32`, and `span.start` is `u32`). Then clippy failed twice on a needless lifetime `'r`, first in the lowered file and then in my own hand-written impl.
2. **What I had to look up:**
   - How a trait method's result lowers: `String from self` gives `&'r str`, a plain `String` gives an owned value, `ref Vec[T]` gives `&[T]`.
   - That multi-bounds `[H: A + B]` and generic traits lower cleanly.
   - Where the lint allow list is (`nikaia-compiler/src/lib.rs:128`).
   
   The brief could have named all three.
3. **Checks run:** `lower-std` twice to the fixpoint, the fast build, clippy, `nikaia --lib modules::` (0 tests, so wasted), eight touched compiler tests at `--both-settings`, the new test on the old binary, and pre-push. The first clippy run was wasted: I could have predicted the lifetime lint.
4. **One change that would have saved the most:** builder.md could say that a `from self` trait result draws `clippy::needless_lifetimes`, both in the lowered file and in the Rust impl, and should be written without the lifetime in the impl.
5. **What the issue lacked:**
   - The issue gave no probe of a generic host trait handing `ref P` through: `rules-gap`.
   - The test's expected keeper line format was in the old Rust only: `knowledge: Lowering | modules.rs keeper_said formatted "`name` (path:line: `text`)", now modules_keeper_said`.
   - `--lib modules::` in the `nikaia` crate holds no tests: `knowledge: Core | cargo test -p nikaia --lib modules:: runs 0 tests; the modules checks are tests/compiler programs`.
6. **Traps the next builder will meet:**
   - Fact: Lowering | A trait method returning `String from self` lowers to `fn m<'r>(&'r self) -> &'r str`; the lowered file needs `clippy::needless_lifetimes` (now in the lib.rs allow list), and the hand-written impl should write `fn m(&self) -> &str`.
   - Fact: Syntax gaps | `KeepsKeeper.span.start` is `u32`, so `.min(i64)` draws NK1102; cast first: `(span.start as i64).min(n)`.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | The program's ledger assembly is now `modules_package_ledger` and `modules_program_of` in crates/nikaia-compiler/src/modules.nika; `ProgramHost` in crates/nikaia/src/modules.rs only hands values through (`infer_group`, `render_finding`, `unit_*`), as of 2026-12-19, commit 244102af.
   - Fact: Ledger and bounds proofs | `contracts::Noted` is now a re-export of `modules::ModulesNoted`; build an empty one with `modules_noted_none()`, not `Default` (2026-12-19, 244102af).
