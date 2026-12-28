1. **Most turns:** getting `1brc.nika` to build against a local winnow-grammar. `nikaia build` ignores a project's `.cargo/config.toml`, so I needed a private `CARGO_HOME` with a `[patch]` entry, and paths of the same length for both builds so the code layout matched. A full `compare-perf.sh` run (4 builds) was second.
2. **Looked up:** how `brc.sh` sets 16 units and the row count; that `NIKAIA_RUNTIME_CONFIG` with `user-pool = 1` runs on one thread; where `fold_loop!` and the fold entry points live in `src/rt.rs`; whether winnow-grammar-model already had a nullable analysis (it did not).
3. **Checks:**
   - Useful: winnow-grammar `cargo test --workspace` and clippy; the new test run with the guard forced off (it hung, so the test is real); callgrind before and after in both builds; md5 of the output.
   - Wasted: the `git push --dry-run`, which the proxy refused with 403.
4. **Biggest saving:** the brief should say up front that the session cannot push to winnow-grammar, and that the deliverable is a format-patch plus the perf table. I would have planned for `Result: partial` from the first turn.
5. **What the issue lacked:**
   - `broke I9`: steps 2 and 3 need a push and a PR in another repository, which a builder cannot do.
   - `wrong I7`: the issue expects about 5 instructions saved a row; I measured 7.8, partly from code layout.
   - `knowledge: Core | nikaia build ignores a project's .cargo/config.toml; patch a git dependency through a private CARGO_HOME/config.toml [patch."<git url>"] instead.`
6. Traps the next builder will meet:
   - `Fact: Core | The session's git proxy allows only the Nikaia repository; a push to keywan-ghadami/winnow-grammar returns 403, so hand changes there over as a format-patch under docs/briefs/.`
   - `Fact: Core | Compare two compiler or dependency builds with paths of the same length; a different path length shifts code layout and callgrind counts.`
7. For the next builder in this work area (no topic section named; proposing "winnow-grammar performance"):
   - `Fact: winnow-grammar performance | Measure: build examples/1brc.nika as brc.sh does (16 units), 1M rows, NIKAIA_RUNTIME_CONFIG with user-pool = 1, under callgrind; output md5 afaaf7a4.`
   - `Fact: winnow-grammar performance | 2026-12-06, wg 2909ed06: 199.91 (optimized) / 202.87 (safe) instructions a row; with patch 558acb2 (fold without empty guard): 192.05 / 195.04.`
   - `Fact: winnow-grammar performance | Key files: src/rt.rs (fold_loop!, fold entries), winnow-grammar-model/src/analysis.rs (consuming_rules, always_consumes), winnow-grammar-macros/src/codegen/expr.rs (fold_parser); compare-perf.sh BASE HEAD for the PR table.`
