1. **Most time:** the regression my own fix caused. The new `part` candidates shifted the rule batches, `sv_simplex.rs` lost two proofs, and that cost another `lower-std` and build cycle. Next were pre-push (killed once at the 10-minute limit, then rerun) and a warm walk cache that made the unfixed binary seem to pass.
2. **Looked up:** how `rules_candidates`, `rules_holding_why` and `derived_element_claims` work together, that rules settle in batches of 512, where walks are kept and how they are keyed, and that `--bless` only writes files that already exist.
3. **Checks:** build, `lower-std` fixpoint, fmt, clippy, warnings, both new tests in both settings and on the unfixed binary, 355 `.bounds` files, 39 `.asserts`, 39 `it` tests, pre-push. Wasted: the killed pre-push, the first `.bounds` comparison (355 false differences from my script), `cargo test --lib bounds_` (matches no test), and warm-cache runs of the old binary.
4. **One change:** builder.md should say to run the unfixed binary with a fresh `XDG_CACHE_HOME`, and to give pre-push `timeout: 3600000`.
5. **Issue:**
   - `complete`; its *To build* asked for the cause to be traced, and the probe and ADRs were right.
   - `knowledge: Ledger and bounds proofs | rules_candidates (bounds_rules.nika) proposes the found rules and derived_element_claims (bounds_derived.nika) the claims at calls; a new shape of index usually needs both.`
6. **Traps:**
   - `Fact: Core | Run scripts/pre-push.nika in the background with timeout 3600000: with a cold target/check-tree it takes longer than 10 minutes.`
   - `Fact: Core | nikaia test --bless writes a .bounds or .stdout only where the file already exists, so create it empty first.`
7. **Same area:**
   - `Fact: Ledger and bounds proofs | Key files: bounds_rules.nika (rules_candidates, rules_holding_why), bounds_derived.nika (derived_element_claims), bounds_walk.nika (bounding_for, bounding_inside).`
   - `Fact: Ledger and bounds proofs | Measure with XDG_CACHE_HOME=<fresh dir> nikaia check F --bounds: kept walks are keyed by content and major WALK_VERSION, so a warm cache shows another binary's result.`
   - `Fact: Ledger and bounds proofs | Found rules settle in batches of 512, so give a new rule kind its own last stage: mixed in, it cost sv_simplex.rs 2 proofs (2026-12-26, before 725e69a022).`
   - `Fact: Ledger and bounds proofs | All 355 .bounds expectations matched with a cold cache, and sv_xor.rs gained 2 proofs (2026-12-26, 725e69a022).`
