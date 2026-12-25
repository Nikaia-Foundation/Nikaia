(1) **Most time:** finding where the warning came from. Grepping the compiler for its text found nothing, because it is rustc's `unused_mut`, passed through. The lower-std/build cycle and clippy cost the most wall time, but those were required.

(2) **Looked up:** that program tests ignore stderr when no `.stderr` file exists, so pinning "no warning" needs an empty one. Also where the resize optimisation lives: `emit_stmt.nika`, in the block emitter's statement loop.

(3) **Checks run:**
- Run: the probe with and without `mut`, the new test on `$NIKAIA_OLD` (twice), the lower-std/build/lower-std cycle, the touched tests, `cargo check -p nikaia-std --features compiler`, clippy and pre-push.
- Wasted: the first fails-before run, which passed for nothing because there was no `.stderr` file. The extra `cargo check` was close to redundant once clippy ran.

(4) **One change that would have saved the most:** builder-facts *Core* should say that an "unused"/"does not need" warning with no NK code is rustc's lint, passed through. The first step should be `nikaia lower` of the probe, not a grep of the checker.

(5) **What the issue lacked:**
- `wrong I7`: the suspected cause, the unused-mut check's list of changing Vec methods in `check_core_*`, was false. The warning is rustc's `unused_mut` on the folded `let mut` the emitter writes.
- `knowledge: Probes | a diagnostic with no NK code is a rustc lint passed through; read the lowered Rust (`nikaia lower`) before searching the checker.`

(6) **Traps:**
- Fact: Core | A program test without a `.stderr` file ignores warnings, so a test that pins "no warning" needs an empty `.stderr` beside it, or it passes before the fix too.
- Fact: Lowering and lower-std | `emit_stmt.nika` folds `let mut xs = []` plus `xs.resize(n, v)` into one `vec![v; n]` / `List::from_elem_in` let (ADR-270 D8 step 1), so the lowered Rust has no `resize`, and since 9e63f6de that let carries `#[allow(unused_mut)]`.

(7) Fact: none
