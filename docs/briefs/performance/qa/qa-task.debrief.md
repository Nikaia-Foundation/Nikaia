1. **Most time:** finding why `packages/logic` was stale. The log showed only the first 40 warning lines, not the `--locked` error, so it took about five cold builds of about 2 minutes each.
2. **Looked up:** how `ledgers.nika --check` decides "stale" and sets `NIKAIA_RUN_WALKS` and `NIKAIA_CACHE_DIR`, and that `unproved.nika` takes `--package`.
3. **Checks:** the bench test, pre-push, the cold `--locked` builds and the single-package unproved check were all needed. The `build` whose follow-up `--locked` ran with `target/` present proved nothing. I did not rerun `bench_yaml_tsv` on an old binary; the red run already showed it failing.
4. **Best single change:** have `ledgers.nika --check` print the `Error:` lines of a failed build instead of `head(out, 40)`.
5. **Missing from the input:**
   - `knowledge: CI and caches | a "ledger stale" whose excerpt is all warnings has its real error at the end of the build output, which the excerpt cuts off.`
   - `knowledge: Core | "nikaia check failed, exit -1" means the process was killed by a signal, usually the OOM killer (see dmesg).`
6. **Traps:**
   - `Fact: Core | Another session may stage and commit in the checkout during a QA run, so check git status and git log again before committing.`
   - `Fact: Core | rm after a cd with a relative path is refused by the permission guard, so give rm full paths.`
7. **Next builder in this area:**
   - `Fact: Ledger and bounds proofs | To reproduce a stale ledger, git archive HEAD (packages, examples, benches, tests, Cargo.toml, Cargo.lock), link crates, and run nikaia build --locked with NIKAIA_RUN_WALKS=1, an empty NIKAIA_CACHE_DIR and no target/; packages/logic took 2m11s wall for a plain build (2026-12-25, 3687c011e4).`
   - `Fact: Ledger and bounds proofs | ledgers --refresh from the previous nikaia.proofs wrote a file that a cold --locked build refuses (sv_cnf.nika:151), and one more build fixed it (2026-12-25, 3687c011e4, fixed in ab8c350d).`
   - `Fact: CI and caches | unproved.nika --check --package crates/nikaia-compiler/src alone took 2m31s wall and gave index 967, overflow 964, division 3; beside clippy, perfgate and ledgers the check was OOM-killed (2026-12-25, 9ef16b9236 and 3687c011e4).`
