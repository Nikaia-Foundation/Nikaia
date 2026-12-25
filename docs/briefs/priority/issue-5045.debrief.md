1. **Cost:** the most turns went to a second defect next to the issue (NK1245 when a package uses its own dependency's types), about 10 turns of tracing that ended as a `Found:`. The most time went to pre-push plus `warnings.nika` on two compiler files, over 10 minutes in one call.
2. **Looked up:** ADR-288 D25, D28 and D30; `as_promised` and `dependency_ledgers` in `modules.nika`; `check_impls` in `traits.nika`; how a test builds a temporary multi-package project.
3. **Checks:** build, `lower-std` with fixpoint, clippy, fmt, pre-push, about 420 test programs in both settings, 42 Rust tests, probes on the old and new binaries. Wasted: the `sync` filter (256 programs, mostly unrelated), `warnings.nika` on the compiler files (re-checks the whole toolchain), and one clippy run whose output my grep hid.
4. **One change:** `builder.md` should say how to record a known defect's `.stderr`: from a run by `nikaia test`, read before the commit. I committed a wrong `.stderr` in 568a5007e7 and corrected it in ac1daf6ff9.
5. **Issue:** `complete`; it left finding the cause to the run on purpose.
   - knowledge: Lowering | A dependency's `"inferred"` sync claim becomes `Sync::Unpromised` in `as_promised` (`modules.nika`), which the program's own inference reads, so it also decides whether a caller is emitted `async`.
6. Traps:
   - Fact: Core | `nikaia run FILE` on a file in `tests/compiler/tests/` only prints a hint, so never redirect it into a `.stderr`; use `nikaia test --filter NAME --bless` or run a copy outside the project.
   - Fact: Core | `scripts/warnings.nika` on a file of `crates/nikaia-compiler/src` runs `lower-std --findings` over the whole toolchain, so run it once, in the background.
   - Fact: Core | A plain `"..."` string may span lines and there is no `"""`, so a test's package source goes in one string with `\"` escaped.
   - Fact: Core | `fs::create_dir` makes one level only, so create `lib` before `lib/src`.
7. Work area, packages and sync promises:
   - Fact: Packages and sync promises | Key files are `modules.nika` (`dependency_ledgers`, `as_promised`, `promised_by_its_trait`), `traits.nika` (`language_trait`, `error_trait`) and `project_members.nika` (`project_members_packages_in`, which reads direct packages only).
   - Fact: Packages and sync promises | The nearest checks are `nikaia test --both-settings --filter package` (58 programs) and `it` with `traits:: package_graph::` (32 tests), all green on 2026-12-25 before commit ac1daf6ff9.
