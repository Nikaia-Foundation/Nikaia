1. **Most cost:** NK1194 ("can pause") on every claim. It turned out that a pub function used from another package must write `sync`, which I learned only from a note in logic's build. Next came the two `--bounds` runs (2.5 min each) and the in-place ledger builds. Then rustc refusals that showed up only under `nikaia test`, not `check`; each needed its own probe package at warn.
2. **Looked up:** that logic's st rules, truth functions and struct fields had to become `pub` (D24 allows it). How the committed ledgers are rebuilt (`scripts/ledgers.nika`, or an in-place build). That no suite step runs `packages/*` tests. That BigInt `compare` returns `Ordering` while `<=` works. That `check --asserts` takes a file, not `--project`.
3. **Checks:** both `--bounds` runs were useful (no site starts needing a check). The `check` of logic-sound missed the test-block errors, so it was half wasted. The 15 tests, `test --std --filter sv_`, the lower-std cycle, clippy and pre-push were all needed. Running `nikaia fmt` on `scripts/gate.nika` was wasted: it rewrote 816 lines, and I restored the file from HEAD.
4. **One change:** builder facts should say: "a function another package calls inside `assert` must be `pub` and write `sync`; then rebuild that package's ledger in place."
5. **What the issue lacked:**
   - `broke I4` | it did not list the visibility widening of logic (pub fns and fields, `sync`) that item 1 needs.
   - `wrong I7` | item 4 assumed the suite might already run packages; nothing runs `packages/*` tests.
   - `knowledge: Lowering | logic is lowered into the compiler, so any logic .nika change needs the lower-std cycle and its lowered files committed.`
   - `rules-gap` | the issue gave no ready probe of one claim at warn, which would have shown NK1194 at once.
6. Traps the next builder will meet:
   - `Fact: Core | nikaia fmt reformats a whole unformatted file such as scripts/gate.nika; do not fmt scripts you only patch.`
   - `Fact: Syntax gaps | check --asserts takes FILE (no --project), and plain check skips test blocks, so run nikaia test before trusting a clean check.`
   - `Fact: Lowering | an unproved assert at warn emits its call operands twice (the failure text re-evaluates them); bind the call with a let first until the Found is fixed.`
7. For the next builder in this area (ledgers and bounds proofs):
   - `Fact: Ledger and bounds proofs | packages/logic-sound (built at warn, tests run by CI next to test --std and by gate --all) holds the D30 claims; census command: cd packages/logic-sound && nikaia check --asserts src/main.nika.`
   - `Fact: Ledger and bounds proofs | census 2026-12-20, commit a2e210474: 43 asserts, 0 proved, 43 checked at run time (14 String field, 27 bool functions over structs and lists, 2 bigint).`
   - `Fact: Ledger and bounds proofs | an in-place nikaia build of packages/logic takes about 70 s (2026-12-20) and rewrites nikaia.contracts, derived, proofs and lock.`

The system says `scripts/gate.nika` changed on disk after my commit. That is not my edit, and I left it alone.
