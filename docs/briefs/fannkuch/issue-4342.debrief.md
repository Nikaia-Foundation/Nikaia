1. **Most time:** two lower-std/build cycles of about 12 minutes each, then the fannkuch count at x86-64. The count showed the fix makes fannkuch slower (218.7 vs 181.5), which only appeared after everything was built and tested. Next came about four probes that printed `checked` because of a cached walk, before I found `--search-unproved`.
2. **Looked up:** where the bounds walk keeps a list's element bound (`bounds_rounds_settled`, `bounding_write`, `BodyShape.roots` in `bounds_shape.nika`), and ADR-prover-found-facts-v1 D1 and D17. Also how `.bounds` test files look, the known-test flow, `--search-unproved`, and how game.nika builds a program for counting.
3. **Checks:** `check --bounds` probes, two cycles, `nikaia test --known` and `--both-settings`, pre-push (area-tests, expectations), clippy, three callgrind counts, objdump. Wasted: the probes read from the cache, the `assert_unchecked` experiment, and the plain-Rust copy of the loop, which did not reproduce the effect.
4. **One change:** for an issue whose *Done when* is a performance figure, count it first. Apply the change to a scratch copy of the program, or hand-edit the generated reads, before building the compiler change. Here a count with unchecked reads would have shown 218.7 in about 15 minutes.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause was in `check_simd.nika`. The real place is the bounds walk's D1 element bounds (`bounding_write`, and the first collecting pass assuming nothing).
   - `broke I5`: the target of 174.2 assumed that removing the check lowers the count. Nobody had measured what LLVM does without the check.
   - `knowledge: Ledger and bounds proofs | check --bounds reuses cached "searched, not proved" walks across a y-version change; pass --search-unproved when probing a prover change.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | A probe of a prover change can print the old "checked" from the cache; run check --bounds --search-unproved.`
   - `Fact: Ledger and bounds proofs | A bounds check LLVM used as a loop bound can cost more when it is proved away: fannkuch_bytes went from 181.5 to 218.7 Ir a permutation at x86-64 once flip[j] was proved.`
   - `Fact: Ledger and bounds proofs | A write whose value reads the same list at a compound index (perm[r + 1]) loses the list's bound in the walk's collecting pass; a name index keeps it.`
7. **Next builder in this area:**
   - `Fact: Benchmarks Game | fannkuch_bytes at x86-64 (n 10): 658,806,786 Ir at ffef6faf0, 793,703,139 with docs/briefs/fannkuch/issue-4342.fix.diff (2026-12-20).`
   - `Fact: Benchmarks Game | To count by hand: copy speed.nika into a scratch package with game.nika's manifest and runtime.toml, run RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64, then NIKAIA_RUNTIME_CONFIG=runtime.toml valgrind --tool=callgrind target/nikaia/bin/game 10, and divide by 3,628,800.`
   - `Fact: Ledger and bounds proofs | A list's element bounds: bounds_shape.nika (roots, seeds) and bounds_walk.nika (bounds_rounds_settled, bounding_write, bounding_element_bounds).`
