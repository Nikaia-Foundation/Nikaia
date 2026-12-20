The run ended before any commit. The migration is built and partly tested, but it is not blessed or committed, and there is no report yet.

1. **Most cost:** migrating the Rust `it` tests. The `[trust]` table is held in one process-wide value (`contracts::program_trust`), so in-process tests cannot set it safely while other tests run in parallel. For each test I had to find a form that kept its intent:
   - **A program's own ledger:** `prove.rs` needed `Ledger::infer_package(&[&parsed], &library)` instead of `Ledger::infer`, because `infer` reads the process-wide std ledger.
   - **Trusted sources:** the trusted file reads became an operator environment read (`env::var("WORDS") ?? ""`), which counts as trusted with no manifest.
2. **Lookups the brief could have handed me:**
   - The full list of `trusted: true` sites, including the Rust `it` tests and the `process`/`net` options.
   - That `adr-396.md` is in `docs/history/adr`, not in the specification's ADR folder.
   - That the spec's Part III text (`30-nikaia-tooling.md`) was already updated.
3. **Checks run:**
   - The build cycle, run 3 times, ended clean at the fixpoint.
   - The filtered `it` tests passed 29 of 30 on the first run; the one failure was the own-ledger problem, and after the fix the `prove::` tests passed 37 of 37.
   - The new and migrated Nikaia tests ran once before blessing.
   - Wasted: one cycle started for a change an earlier build had already picked up.
4. **One change:** the brief should list every Rust `it` test that uses `trusted: true`, and say that the process-wide table rules out setting `[trust]` from a manifest inside an in-process test.
5. **What the issue lacked:**
   - It names "six tests" but not the 8 Rust `it` files that use `trusted: true` (7 to migrate; `options_only.rs` uses its own function and keeps it): broke I5.
   - It does not say whether D4 removes `trusted:` from `process::run`, `Child::wait` and the `net` reads too: rules-gap.
   - knowledge: Lowering | A nikaia.toml with no `[package]` prints a warning, but its `[trust]` is still applied.
6. **Traps for the next builder:**
   - Fact: Core | An in-process `it` test cannot set `[trust]` safely, because the table is one global value and parallel tests overwrite it; pass `trust_sources(&mut library, &table)` on a parsed ledger and use `Ledger::infer_package(&[&parsed], &library)`.
   - Fact: Lowering | A ledger string entry cannot hold quotes, so `[trust]` entries are written as `[trust] files: DIR`.
7. **For the next builder in this area:**
   - Fact: Trust and provenance | Key files: `trust.nika` (`covered_by`, `trust_sources`, `trusted_help`), `contracts/mod.rs` (`std_ledger` variants per table), `project.rs` (sets the table where settings are resolved); test with `nikaia lower --trust` on a probe (2026-12-03, uncommitted work on `develop`).
   - Still to do: bless and review the 7 Nikaia tests, run fmt, clippy, the unit tests and pre-push, then write the report and commit with `Fixes #2769`.
