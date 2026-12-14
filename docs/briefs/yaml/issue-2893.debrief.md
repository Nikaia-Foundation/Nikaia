1. **Most time:** getting a baseline binary to compare against. The first `git archive` build of HEAD reused a stale `tether` build: the archive's file times are the commit's, so cargo saw nothing new. After that, I chased why CI's 5.24G count doesn't match the 2.9G I measure here for the same command.
2. **Looked up:** where the baseline lives (`benches/perf.baseline`) and which commit blessed it, how CI runs the job (`suite.yml`, `[profile.perf]`), and the fact that no driver binary older than the suspected commit was kept. The brief could have handed me the baseline commit and the binaries available.
3. **Checks:** callgrind of HEAD, of the fix, of the two earlier driver binaries, of the baseline commit (bisect profile) and of HEAD and the fix (perf profile, warm and cold cache); the three test filters; the `lower-std` fixpoint; pre-push. Wasted: the cold-cache pair (no difference), the first failed HEAD build, and the fast-profile figures, which only repeated the perf A/B.
4. **One change:** the issue should hold a local reference figure, the command with its profile and its count at the baseline commit and at the red commit, so the builder can compare without rebuilding the past.
5. **The issue:**
   - `wrong I7`: the suspected passes cost about 0.24 %; the bounds prover's growth (`bounding_while`, `bounding_if_join`, `proofs_ask`) is larger, though it differs between build profiles.
   - `rules-gap`: no rule asks a perf issue to say how CI's count maps to a local callgrind run (5.24G against 2.9G).
   - `knowledge: Measuring | perfgate's counts are not local callgrind's Ir; compare ratios, not absolute figures.`
6. **Traps:**
   - Fact: Core | A `git archive` copy built into the shared `target/` reuses stale path-dependency builds unless its files are touched (`find DIR -type f -exec touch {} +`), since the archive's mtimes are the commit's.
   - Fact: Measuring | A custom cargo profile added to an archive copy's `Cargo.toml` (`[profile.bisect] inherits = "release"`) builds an old commit into the shared `target/` without overwriting `target/fast/nikaia`.
7. **For the next builder (perf gate):**
   - Fact: Measuring | `check.gate`, measured on 2026-11-28 with `valgrind --tool=callgrind BIN check --bounds scripts/gate.nika` on a perf-profile build: 1982ca30f counts 2,906.1M Ir, and the hand-back fix (e268088f) 2,896.6M; CI reported 5,241M for 1982ca30f.
   - Fact: Measuring | On 2026-11-28, same command, release with 256 codegen units and no incremental build: 05af15625 (the baseline commit) counts 2,628.0M and 1982ca30f 2,978.6M; the growth is in the `bounds_walk` functions and `proofs_ask`.
   - Fact: Measuring | On 2026-11-28, the cache does not move the `check.gate` count: with an empty `NIKAIA_CACHE_DIR` it is 2,905.7M against 2,906.1M warm (1982ca30f, perf profile).
