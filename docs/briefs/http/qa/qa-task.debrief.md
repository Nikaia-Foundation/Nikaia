1. **Most time:** telling intended drift from defects. The proofs tests needed a new solver-reaching probe (several tries), and the spec drift needed old and new blocks compared.
2. **Looked up:** which steps the driver's short checks run after `cargo test --test it` (`drive_watch_tests` in `scripts/drive.nika`), and where Part I refuses a lone `;`.
3. **Checks:** the five failing tests, the Referendum logic test, `--lib`, `test --std`, `lowered_digest`, clippy and pre-push. Clippy was close to wasted, as only two test files of Rust changed. `ledgers --check`, the work gate, unproved and perfgate were not run.
4. **One change:** have `qa-input.txt` name, per failing test, the last commit on the lane that touched its subject, and say which short-check steps never ran.
5. **What the task lacked:**
   - `rules-gap`: the input listed only the two unpushed briefs, but some failures seem to come from older merged commits (suspected for the proofs and range tests, not bisected).
   - `knowledge: Core | The driver's short checks stop at the first red step, so later steps have not run on the batch.`
6. `Fact: Core | A test that needs a nikaia.proofs entry needs a check the bounds walk cannot settle by a precondition proved at the call; 2 * m - n + 1 under three asserts still reaches the solver.`
   `Fact: Core | A specification block whose verdict changes in EXPECTED.txt is run by itself first, since a regenerate would have recorded the refused http::Server(; ...) form.`
7. `Fact: none`
