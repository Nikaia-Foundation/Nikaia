1. **Cost:** two compiler defects (NK1343) and their two `lower-std`/build cycles, of about 8 and 5 minutes. The second cycle came from not probing the method form of the lifetime defect before the first build. The before/after runs took about 7 minutes each for yaml and 1BRC; yaml, 1BRC and wide-ops each had to be restarted once.
2. **Looked up:** ADR-static-link-v1 D1, ADR-prover-checks-v2 D11, ADR-output-buffering-v1 D3, how `bench-history.yml` keys its kept Rust rows, and where `emit_function.nika` names lifetimes.
3. **Checks:** all seven benches before and after, `file` on the binaries, both new tests on the old and new compiler, about a dozen `tests/compiler` filters, clippy and pre-push. Wasted: a 10-minute wait loop that never matched the date format, a `cargo test --lib` with 0 tests, and one `check` of the yaml bench that passed code rustc then refused.
4. **One change:** the brief should say "run each named bench once at HEAD before editing"; that shows broken benches in the first minutes.
5. **Issue lacked:**
   - `broke I9`: `benches/brc/human/build.sh` is missing from the list of builds, and its `*.nika` grep cannot find it.
   - `rules-gap`: nothing said that wide-ops and 1BRC did not run at HEAD.
   - `knowledge: Measuring | bench-history.yml keeps the Rust rows under a key, so a changed Rust build needs a changed key.`
6. **Traps:**
   - `Fact: Measuring | RUSTFLAGS with +crt-static fails on any proc-macro dependency unless Cargo gets --target host-tuple, which moves the binaries below target/<triple>/release.`
   - `Fact: Probes | nikaia check on a bench script does not run rustc, so run it once (--tsv --dry-run where it has one) before a long measurement.`
7. **Next builder (Measuring):**
   - `Fact: Measuring | NIKAIA=<binary> nikaia run benches/game/game.nika takes about 4 minutes for every problem, yaml and 1BRC about 7 each (2026-12-22, 10d49ea8e3, 4 cores).`
   - `Fact: Measuring | Overflow checks in Nikaia's default build cost spectral-norm 16.4 against 8.5 instructions a matrix entry and fannkuch-redux 109.7 against 68.8 a permutation (2026-12-22, 10d49ea8e3).`
   - `Fact: Measuring | A par_iter walk pays 127 instructions an element in io::out_point even when nothing is printed (2026-12-22, 10d49ea8e3, benches/par-map).`
