1. **Most turns:** recording the `.bounds` files. I first ran `check --bounds` from inside `tests/compiler`, which checks every package file and gave wrong output. I had to restore two files and record them again with `nikaia test --bless --filter NAME`, which also needs an empty `.bounds` file created first. After that, designing the scope (`scope_of`) for a binding declared again inside a nested block or `for` took the most time.
2. **Looked up:** how `binding_reason`/`lacks_in` walk the function body, how ADR-361 D7 says the counter reason must name the loop raising the binding the site reads, and how `.bounds` expectations are recorded. The brief could have named `bounds_reasons.nika` and those functions in its *Locations*.
3. **Checks:** the repro on HEAD, the new test against the old binary (failed) and the new one with `--both-settings`, an old-vs-new `check --bounds` diff over all 167 `.bounds` tests, the 9 stdout tests quoting these reasons, `test --std --filter bounds`, the `lower-std` fixpoint, clippy and pre-push. Wasted: the first hand-made `.bounds` recordings.
4. **Change:** a builder-facts line saying `.bounds` files are recorded only with `nikaia test --project tests/compiler --bless --filter NAME`, a new test needing an empty `.bounds` file first.
5. **What the issue lacked:**
   - `knowledge: Lowering | the bounds reasons are built in bounds_reasons.nika (binding_reason, lacks_in), which matched a name anywhere in the function body, not the binding in scope at the site.`
   - `rules-gap: the issue did not say which existing .bounds expectations carry the same wrong reason; two tests had to be re-recorded.`
6. **Traps:**
   - `Fact: Core | a .bounds file is recorded with nikaia test --project tests/compiler --bless --filter NAME after creating it empty; running check --bounds inside tests/compiler checks every package file and gives the wrong output.`
   - `Fact: Ledger and bounds proofs | a change to a reason in bounds_reasons.nika can change other tests' .bounds files; diff old against new check --bounds over all .bounds tests before committing.`
7. **Next builder in this area:**
   - `Fact: Ledger and bounds proofs | the reasons are in crates/nikaia-std/src/compiler/bounds_reasons.nika; scope_of(block, name, site, words) finds the binding a site reads (722aaade, 2026-12-09).`
   - `Fact: Ledger and bounds proofs | 167 tests in tests/compiler/tests carry a .bounds file (counted 2026-12-09, at HEAD 986b3638f, before 722aaade).`
