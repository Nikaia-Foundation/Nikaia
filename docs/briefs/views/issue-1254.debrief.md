1. **What cost the most.** The first run of the migrated `tests/compiler` programs failed all 545 tests. One migrated library file (`src/lookup_beside.nika`) broke the shared library and cost a full rerun. After that came sorting 91 failures, because `nikaia test` prints the reasons in a `failures:` section after every result line.
2. **What I looked up.** ADR-views-v5 D8, D12 and D16 (that a struct or tuple result's source is inferred). How `migrate.rs` refuses a package with dependencies. Where `tests/errors` is used. Whether item (3) was already built: that took finding commits 2a745d3c8 and 8af6b1119 and running the tests.
3. **Checks.**
   - Run: the `migrate_views3` filter, the 545 migrated `tests/compiler` tests (twice), the batch-1 tests, a baseline of batch 1 on a HEAD copy, `tests/language` three times, pre-push three times.
   - Wasted: the first `tests/compiler` run, made before checking that the package's `src/` still compiled. The batch-1 script, whose `tail -120` lost the `tests/language` part.
4. **Change that would have saved the most.** A builder.md rule for mass migration: migrate a package's `src/` first and check it on its own, then the tests; keep a file only where its tests pass; revert the rest per file and sort the failures by first error.
5. **What the issue lacked.**
   - `broke I4`: item (3) was already built and tested but left unticked.
   - `rules-gap`: migrating the remaining files depends on the checker building D8/D12/D15/D16 for values other than text, and the issue does not name that dependency.
   - `knowledge: Checker and views | after dropping ref, a plain parameter handed back (a struct, or text the caller later changes) still counts as kept or owned, so migrated files fail on checker gaps, not on the tool.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia migrate views-3` over a package's `src/` can break every test of that package at once, so check `src/` with one test before running the migrated tests.
   - Fact: Core | `nikaia test` prints each failure's reason only in the `failures:` section at the end, so parse the first line after each `--- program` header there; a `tail` of the run shows only FAILED lines.
   - Fact: Checker and views | `migrate views-3` refuses any package with dependencies, Rust-only ones too (`migrate.rs` `keeps_in_package`); migrating a scratch copy without the `[dependencies]` table works.
   - Fact: Checker and views | a test run rewrites `nikaia.contracts`, `nikaia.derived` and `nikaia.lock` after a migration; they belong in the commit, and pre-push fails on a stale `nikaia.derived` until `nikaia build` runs.
7. **For the next builder in this area:**
   - Fact: Checker and views | on 2026-12-13 at b05e0f78, 217 `.nika` files under tests/examples/packages/benches still wrote `ref` in a type, counted with `grep -rlE '(:|->|\[|\(|,)\s*ref\s+[A-Z(]' --include=*.nika`, excluding `/target/`.
   - Fact: Checker and views | migrating 570 `tests/compiler` files took 1m47s of wall time (2026-12-13, at 6a9e6b5fb).
