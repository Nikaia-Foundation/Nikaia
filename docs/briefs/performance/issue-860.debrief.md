1. **Most turns:** a measuring artifact. Valgrind's banner on a child's stderr reached the linker inside rustc, and rustc turned it into a "linker stderr" warning. nikaia lowered that warning again and stored it in the slot, so it was replayed on later runs (about 300 M extra per row) until I added `--log-file` and cleared the cache entries. The second-largest cost was learning that `nikaia run` `exec`s the program (counts lost without `--dump-before=execve`) and that a fork's first dump copies the parent's counters. A Python edit of my own file also cut `main` out once.
2. **Looked up:** what keys the run cache (`project_drive_kept_root`, `ran_key` in project.rs, `run_fast::compile`), where the warm path gets the rustc version (`comptime_run::rustc_version`, not orchestrator), and that #2421 had already built #2529 and #2530.
3. **Checks:** `nikaia check`/`fmt` on bench.nika, four full bench runs (about 1m45 each), pre-push, the commit dry run. Two bench runs were wasted on the valgrind-stderr artifact, and one 3a run because adding a comment line shifts the places table and so changes the Rust.
4. **One change:** a builder-facts line on measuring `nikaia run` under callgrind: dump before exec, drop fork-copy dumps, send valgrind's output to `--log-file`, start from a cleared cache entry.
5. **What the issue lacked:**
   - `wrong I7`: it says every start asks `rustc --version` via `orchestrator::project::rustc_version`; no rustc child runs on the warm path, the version comes from a held stamp.
   - `broke I7`: the cause of the warm-run cost was left unmarked; it is ld.so dynamic binding (98.9 % of the program) plus the std fingerprint walk.
   - `knowledge: Core | #2529 and #2530 were already built by #2421 (commits c54e7174b, 4f2c15cf4).`
6. Traps:
   - `Fact: Core | Under callgrind with --trace-children, valgrind's stderr reaches rustc's linker and becomes a warning that nikaia relowers and replays from the slot; always pass --log-file=DIR/valgrind.%p.log.`
   - `Fact: Lowering | Adding a line to a run file shifts the places table and changes the generated Rust; only a change that keeps the line count (a comment's text) reuses the slot.`
7. Performance facts:
   - `Fact: Performance | benches/hello/bench.nika counts start-up with callgrind --branch-sim=yes --trace-children=yes --dump-before=execve; run with NIKAIA=target/fast/nikaia nikaia run benches/hello/bench.nika.`
   - `Fact: Performance | 2026-11-21, c5c2c38a5: Python 40.4 M; built binary 0.51 M; warm run 50.2 M (program 40.9 M, 98.9 % ld.so; nikaia 9.3 M); edit with Rust unchanged 310 M; edit with Rust changed 698 M; new file 638 M.`
   - `Fact: Performance | 2026-11-21, c5c2c38a5: nikaia's warm 9.3 M is 6.24 M comptime_bundle_run_fingerprint walking std's source tree, 1.31 M clap, 0.64 M ld.so before main.`
