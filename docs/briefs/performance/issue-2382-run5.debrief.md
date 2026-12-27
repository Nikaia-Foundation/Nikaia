1. **Most turns:** working out where the allocations happen. Call counts in `callgrind_annotate --tree=caller` ignore `--toggle-collect`, so I had to build a script (`incl.sh`) that reads the inclusive allocation count from `__rust_alloc` self Ir / 20. After that came waiting on the test filters (rule 64, lends 40) and on the comparison of `check --bounds` on libraries.nika, which ran past 600 s.
2. **Looked up:** how `ProverScope` is built (about 20 BTreeSet/BTreeMap fields, roughly 52 allocations per clone); the `-> ref T? from self` view-return form, and that a local copy in it draws NK1104; and the clone sites inside `prover_if` and `prover_blocks_in`.
3. **Checks run:**
   - Useful: callgrind before and after; the output comparison against the old binary on three files; five test filters (138 tests); pre-push.
   - Wasted: the inclusive counts of `prove_with_published`, `contracts_as_promised` and `std_library` (each under 8k), and reading the 119 `Ty::unseen` callers, which settled nothing.
   - Weakest claim: the report's `Issue: met I1-I13` was written without checking each rule one by one.
4. **One change that would have saved the most:** builder.md should hand over the inclusive-count recipe: `--toggle-collect=PATTERN`, then the `__rust_alloc` self Ir / 20, because the call counts ignore the toggle.
5. **What the issue lacked:**
   - `rules-gap`: the issue gave no estimate of the share that `ProverScope` clones hold. They are about 56k of the 107k the target asks for, so most of the target was out of reach from the start without the design decision.
   - `knowledge: Core | callgrind's (Nx) call counts are not limited by --toggle-collect; count allocations inside a function as __rust_alloc self Ir / 20.`
6. **Traps:**
   - `Fact: Lowering | a "-> ref T? from self" method must return the indexed path itself (self.a[i][j]); binding it to a local first draws NK1104.`
   - `Fact: Core | nikaia fmt on a touched .nika also reformats unrelated unformatted code elsewhere in the file; drop those hunks by hand before committing.`
   - `Fact: Core | lower-std rewrites crates/nikaia-std/src/compiler/nikaia.proofs (trace lines) when a prover file changes; it belongs in the same commit.`
7. **For the next builder in this area:**
   - `Fact: Compiler allocations | measure: valgrind --tool=callgrind target/fast/nikaia check --bounds scripts/gate.nika, then sum the (Nx) of __rust_alloc's callers in callgrind_annotate --tree=caller.`
   - `Fact: Compiler allocations | 2026-12-08: 1,206,855 at the start → 1,154,389 after 9b54d8e8 (Ir 837.2M → 822.7M).`
   - `Fact: Compiler allocations | 2026-12-08, 9b54d8e8: ProverScope::clone is 1,074 calls costing about 56k allocations (prover_if's then side at prover_walk.nika:4016, prover_for, prover_calls_in); cutting it needs shared or copy-on-write sets, which waits for a decision.`
   - `Fact: Compiler allocations | 2026-12-08, before 9b54d8e8: Ledger::clone (Rust, nikaia::project) costs 16k allocations, Ty::unseen 12.6k spread over 119 call sites, CheckState::binding 28k (now partly replaced by binding_view).`
