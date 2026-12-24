1. **Time:** the waiting: the unproved listing over the compiler (3m29s), the `lower-std`/build/`unproved --check` cycle, and the clippy, grammar-test and pre-push run. There was little turn waste.
2. **Lookups:** the red line said "index 987 (ledger 986), `grammar_types.nika` 3 (ledger 2)" but not which site was new. I found it by listing the file's refusals and running `git blame` on each.
3. **Checks:** `unproved.nika --check`, clippy, the grammar tests with both settings and pre-push all passed. The early `cargo build` was a no-op, and `cargo fmt --all` had no Rust of mine to format.
4. **One change:** `unproved.nika --check` should print the sites in a grown file that the unpushed commits added (by blame), with file and line, so QA does not have to list the whole package.
5. **Missing from the input:**
   - The new site's line and commit: `rules-gap`.
   - Nothing else: the input had the failing command and the counts.
6. Fact: Core | A red `unproved.nika --check` names only the file and count; list the sites with `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error 2>&1 | grep -A14 'FILE.nika:'` and `git blame` each line to find the new one.
7. Fact: Ledger and bounds proofs | Listing the compiler package's unproved sites through `assets.nika` took 3m29s wall, 10m34s CPU (2026-12-23, HEAD 8315f32bd8).
