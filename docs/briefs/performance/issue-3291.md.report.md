Result: done
Files: .github/workflows/bench-history.yml
Commit: bench-history workflow: count the yaml package against the Rust YAML libraries after the game
Body: Three commits. 5a7c66b8: benches/yaml/bench.nika --tsv [--rust-from FILE] [--dry-run] prints rows `suite case variant instructions mispredicted` (suites yaml-events, yaml-load, yaml-typed; variants checks-on, checks-off, libyaml, saphyr-parser, serde_yaml, saphyr; Rust counted with checks off); the input `suite` is never taken from FILE since its cases are those the day's programs agree on; without --tsv the table path is unchanged. bd8ea275: tools/bench-history.nika takes every variant other than first/speed/checks-on/checks-off as a Rust program and divides by the fastest one of the day, suite and case (the game's single `rust` row gives the same figures, its page test unchanged), draws yaml-* panels (checks-on dashed, checks-off solid) and a yaml table in the README's columns, Rust rows with empty checks-on cells; it now pairs only the 30-day window's rows. This commit: a workflow step `Count the yaml package` (continue-on-error, so a failed yaml count keeps the game day) that runs `bench.nika -- 1 --tsv`, keeps the Rust rows as rust-yaml.tsv on the branch keyed on benches/yaml/Cargo.lock + facade/Cargo.toml + rustc + size, and appends its rows to run.tsv.
Fixes: #3291
Tests: bench_yaml_tsv (new, dry-run rows with and without --rust-from) and bench_history_append, bench_history_page (YAML rows added to the fixture) pass with target/fast/nikaia; a real `bench.nika -- 1 --tsv` here took 11m23s cold and gave 43 rows (yaml-events large: checks-off 234,814,975 against saphyr-parser 306,976,740, 2026-12-06 at c740baa62), which append and page turned into the yaml table and 38 polylines; workflow YAML parses; pre-push green; no Rust changed, so no cargo build/clippy.
Gate: green
Deviation: the Rust rows are kept in a file of their own beside rust.tsv (rust-yaml.tsv) rather than in rust.tsv itself, since the two are keyed on different Cargo.locks; the Rust programs are still built every run because the suite's case list and the same-output check need them.
Found: none
Needs: none
Changelog: Benchmark history | The performance page's daily history also shows the yaml package against unsafe-libyaml, saphyr-parser, serde_yaml and saphyr (events, trees, typed records), as panels of their own and a table in the columns of benches/yaml/README.md.
Issue: broke I9: Done when needs a dispatched run of bench-history.yml on GitHub, which a builder cannot start
Comment: #3291 Built in three commits (bench.nika --tsv, bench-history page yaml panels and table, workflow step); left for the supervisor: dispatch bench-history.yml on main once it is promoted and check that history.tsv on bench-history gets yaml-* rows and the performance page shows the yaml panels. The yaml lane should hear that benches/yaml/bench.nika gained --tsv.
Friction: none
Disk freed: target/yaml-bench (761 MB) removed after the real run; target/nikaia-project-tests 2.7G, disk 8.8G free, no new cache entry over 100 MB
Reviewed: ebed6178036868d09d66c837edaa424a20f3747376e74a5fbe8a7099e1578d6f
Pushed: local c041a20c05a0f545ee774acaed59dcd841de2c25
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
