1. **Most time:** waiting on runs, not searching. The `lower-std` + build cycle, the test bless, the `it` tests and clippy + pre-push each took one background run. Finding the cause took about 4 turns because the issue's suspected cause pointed straight at it.
2. **Looked up:** whether a ledger signature's `params` include `self` (`takes_a_receiver` in `ty.nika`). Also how the checker calls `lends_in_own` on methods (it adds `+1`/`offset` for `self`). The brief could have named the `lends_in_own` callers in the checker as the pattern to copy.
3. **Checks:**
   - Per-shape probe packages on `$NIKAIA_OLD`: useful, they found the enum and record shapes failing too.
   - Fails-before run of the test: useful.
   - One cycle, then the fixpoint check, the new test, the `c_library`/`bind_`/`c_export` filters, `it c_library::`, clippy and pre-push. All useful.
   - The `it c_library::` run partly overlapped the program tests.
   - None wasted.
4. **One change:** for a cexport issue, say which existing `tests/compiler` filters cover C libraries (`c_library`, `bind_`, `c_export`). That saves the grep for touched tests.
5. **What the issue lacked:**
   - `wrong I10`: it guessed the `Choice` and callback arms. The `Choice` arm failed as predicted, but the callback arm uses `cx_code_at_once`, not `cx_lent`. It also missed the `Record` (extern struct by value) arm, which failed too.
   - `knowledge: Checker and views | lends_in answers false for every receiver-taking contract's non-view parameter unless it is the program's own (lends_in_own), and contract positions count self.`
6. Fact: Ledger and bounds proofs | A change to a compiler `.nika` makes `lower-std` add lines to `crates/nikaia-compiler/src/nikaia.proofs`; they belong in the same commit.
   Fact: Checker and views | A position given to `lends_in`/`lends_in_own` for a method counts `self` as 0, so a caller indexing arguments without the receiver adds 1.
7. Fact: Lowering and lower-std | One cexport.nika body change cost a cycle of about 1.5 min (lower-std, build, fixpoint) on 2026-12-19 at 4b78efcd1; the second lower-std left lowered/ unchanged.
   Fact: C library | A probe of an exported shape is a scratch package with `artifact = "c-library"` and `nikaia build`; an NK1343 "mismatched types" at `gen:N` means the wrapper and the lowered method disagree on lending.
