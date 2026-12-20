1. **Most time:** waiting on the background runs: the cycle, two cold `lower-std` runs on copies of HEAD, the 892 tests, clippy and pre-push. Only a few turns went to thinking. Checking whether the units share an interner took about 5 turns (winnow-grammar source, then `parse_unrefined`).
2. **Looked up:**
   - The interner layout: one `InternerContext` (an `Arc`) per parsed file, from `ParseContext::default()` in `parse_unrefined`.
   - That a struct field can hold a `ref` (`Asked` does), which made item 1 possible without a new form.
   - How to run a cold `lower-std` (`--sysroot COPY/crates`, `NIKAIA_LOWER_CACHE_SALT`).
3. **Checks run:** the cycle, cold A/B `lower-std` with `diff -rq` (doubled as the byte-identity proof), 892 filtered tests, `cargo fmt --check`, clippy, pre-push.
   - **Wasted:** clippy. The only Rust that changed was lowered output, and the build had already compiled it. A trial `nikaia fmt` of `views.nika` was also wasted: it reformatted 200 lines in the pre-#2976 style, and I reverted it.
4. **Brief change:** state up front that "is the interner shared?" is settled in `parser/mod.rs:853-860` (one interner per file). That would have saved the lookup and given the right shape for item 2 at once.
5. **What the issue lacked:**
   - `wrong I7`: item 2 assumed the `ResultPackage` interner might serve every unit; each file has its own interner, so converted `Type`s are per unit.
   - `knowledge: Lowering | a struct field may hold a ref (Asked, Unit), and the lowering gives the struct a lifetime per ref field`.
6. Traps for the next builder:
   - Fact: Core | Each parsed file has its own `InternerContext` (`parse_unrefined` builds a fresh `ParseContext`), so a `Symbol` or `Type` made with one unit's interner is meaningless in another.
   - Fact: Core | `nikaia fmt` on `views.nika` rewrites about 200 lines of the pre-#2976 `if`-head shape; keep a copy, fmt it, and commit only your own hunks.
7. For the next builder in this area:
   - Fact: Measuring | A cold `lower-std` A/B with per-pass ledger times: `git archive HEAD crates packages Cargo.toml Cargo.lock | tar -x -C X`, then `NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=<new> nikaia lower-std --sysroot X/crates`; sum the `ledger <pass>` lines across packages, and `diff -rq` the two copies to prove the output is identical.
   - Fact: Measuring | Cold `lower-std`, summed over packages, 2026-12-20, 946c78000 against commit 6a915517: `result_sources` 2.909 s → 0.375 s, `places_stored` 7.244 s → 4.154 s, ledger total 85.1 s → 78.3 s (wall time, one run each).
   - Fact: Measuring | After 6a915517, about 4 s of `places_stored` remains in `package_view_fields` (`tier_written_type` per unit); moving it out needs a package-wide interner or a cached form of the ledger types that holds no `Symbol` (#4371 item 2).
