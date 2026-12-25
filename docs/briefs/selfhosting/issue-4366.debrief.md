1. **What cost the most:** waiting for builds and lowering, not the cause. Reproducing on a HEAD copy took a 3.5-min `lower-std --sysroot`. I lost a full cycle to two view/owned refusals in a small match (NK1106, NK1103), and only `lower-std` showed them. I also lost a few turns polling background tasks.
2. **Looked up:**
   - Part I 9.2 (`pub comptime` is visible to other packages): this showed it was a defect.
   - Part I 2.4 (an untyped literal takes the first of `i32`/`i64` that holds it).
   - The ledger reader/writer split: ledger.nika reads, ledger_text.nika writes, ledger_items.nika builds the entries, ledger_ops.nika `absorb_into`.
   - That `LEDGER_INFERENCE` lives in crates/nikaia/src/ledger_columns.nika.
   - That `nikaia build`, not `check`, rewrites a package's `nikaia.contracts`.
3. **Checks:**
   - Useful: the fails-before run on `$NIKAIA_OLD`, `--both-settings --filter comptime`, the issue probe on the HEAD copy, clippy, pre-push.
   - Wasted: my first `nikaia check` on the packages (writes nothing), the background wait scripts, and `cargo test -p nikaia-compiler --lib ledger`, which ran 0 tests.
4. **One change:** builder facts should say that a string-literal `if`/`match` arm into an owned `String` field draws NK1106/NK1103. Put each literal straight into the struct field. That would have saved a cycle.
5. **What the issue lacked:**
   - `rules-gap`: the issue's expected result was "no NK1245". In a plain two-package project the old binary gave NK1343 instead, so the symptom depends on the shape.
   - `knowledge: Ledger and bounds proofs | The ledger had no table for constants, so a dependency's pub comptime fell to Ty::Unknown in check_core_expr_path.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia check` writes no ledger: regenerate a package's committed `nikaia.contracts` with `nikaia build` in its directory.
   - Fact: Lowering | `Ty::Named { name: if c { "i32" } else { "i64" } }` lowers fine, but binding that `if` (or a `match` with block arms) to a `let` first draws NK1103/NK1106.
   - Fact: Core | `nikaia test --known` keeps the `// Known defect:` first line when it moves a test into `tests/`, and so do 50 existing tests.
7. **Ledger work area:**
   - Fact: Ledger and bounds proofs | A new ledger table touches ty.nika (Ledger field and `blank()`), ledger_items.nika (`declare_items`), ledger_text.nika (`contract_text`), ledger.nika (KIND grammar, Section, `read`), ledger_ops.nika (`published_entries`, `absorb_into`) and the checker's reader (commit 1017e846, 2026-12-20).
   - Fact: Ledger and bounds proofs | Only packages/logic and tests/build-time commit contracts with a `pub comptime`; both gain `[const."NAME"]` tables (2026-12-20, 1017e846).
   - Fact: Ledger and bounds proofs | `LEDGER_INFERENCE` was not renamed for the const table. Renaming it rewrites 43 committed `nikaia.derived` files. The lowering cache key in sysroot_cache.nika (~430) does not include `constants`; that it should is a guess I did not check (2026-12-20).
