1. **Most cost:** `nikaia fmt` rewrote untouched hunks in three files. My first attempt to remove them (`git apply -R --unidiff-zero`) put hunks in the wrong place. I fixed it by rebuilding each file as HEAD plus only my hunks: about 6 turns. The build cycle itself (about 10 min) cost the most time.
2. **Looked up:** where `Ledger` is defined (`ty.nika`) and every place it is merged or hashed (`ledger_ops` absorb and `published_entries`, `sysroot_cache`). Also how step 1 swaps a trait's parameters (`bound_replacements` in `check_decls.nika`, found in the step-1 commit), and how to turn a type back into text (`written_ty(...).shown()`). The brief could have named those three merge/hash places.
3. **Checks run:** one lower-std/build cycle plus a fixpoint build; the three trait tests; `it contracts:: package_graph:: ledger` (128 passed); clippy; pre-push twice. The second pre-push was wasted: I edited a test-package comment after the ledgers were written, so `derived` went red.
4. **One change:** builder.md should say: "Run `nikaia fmt --check` on HEAD's copy of a file before editing it; if HEAD is not formatted, edit without running fmt."
5. **Issue gaps:**
   - `knowledge: Packages | a test package's names are shared across all files in tests/compiler/src, so names the issue picks (Shelf) may clash with NK1148.`
   - `rules-gap: the Done when names a package "stores" that tests/compiler cannot hold without a new dependency; nothing asks an issue to check its test fits the test project.`
   - Otherwise complete.
6. **Traps:**
   - `Fact: Core | HEAD's check_decls.nika, ledger.nika and ty.nika are not in fmt's style (the body under a multi-line if condition), so fmt rewrites lines you never touched; keep only your hunks with a normal-context git apply, never -U0.`
   - `Fact: Tests and the gate | editing any tests/compiler/src file, even a comment, makes nikaia.derived stale for pre-push; rerun the test that builds the package before staging.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | a new Ledger field goes in ty.nika (with blank()), ledger_items.nika (filled), ledger_text.nika (written), ledger.nika (read), ledger_ops.nika (published_entries and absorb_into) and sysroot_cache.nika (hashed only where it holds something, so std's cache key does not move); as of 92f60820, 2026-12-16.`
   - `Fact: Ledger and bounds proofs | an impl of a generic trait that leaves out the trait parameter's bound reaches rustc as NK1343, at 92f60820, 2026-12-16.`
