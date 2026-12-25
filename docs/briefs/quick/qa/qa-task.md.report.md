Result: partial
Files: tests/compiler/tests/drive_cleanup.nika
Commit: drive_cleanup's runs keep the real CARGO_HOME and RUSTUP_HOME beside the fake HOME
Body: As drive_watch already does (tests/compiler/tests/drive_watch.nika). With a fake HOME and the real user cache, a Cargo run took CARGO_HOME from the fake HOME and built the cache's shared crates again (cfg-if rewritten, its .d naming the fake registry), which can leave a bundle another test links against stale (NK1343 "newer version of crate").
Tests: drive_cleanup ok before the change (warm cache, and an empty XDG_CACHE_HOME) and after it; solver_regress and solver_run not rerun, the input shows them passing alone (14 s), their red was a 300 s timeout under load
Gate: green
Deviation: the NK1343 of the red short checks was not reproduced, so there is no fails-before run; the change removes a shown mechanism that can cause it, not a proved cause
Found: two builds sharing one user cache under different CARGO_HOME rewrite the same dependency outputs in ~/.cache/nikaia/rlib: `XDG_CACHE_HOME=c nikaia run a.nika` (a.nika: `fn main() throws { println("a") }`), then `HOME=$PWD/h XDG_CACHE_HOME=c nikaia check e.nika` (e.nika: `fn sq(n: i64) -> i64 { return n * n }` / `comptime A = sq(3)` / `fn main() throws { println(f"{A}") }`) with RUSTUP_HOME set changes the md5 of build/cfg-if/*/out/libcfg_if-*.rlib and its .d names h/.cargo/registry; expected: outputs a trusted bundle record links against are not rewritten (the record's stamp holds no transitive dependency, suspected cause of NK1343, comptime_bundle.nika comptime_bundle_read_record)
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the red test's output shows the NK1343 but not when it ran or what else was building in the user cache
Disk freed: probe caches under /tmp/qa-task removed; 22 GB free, target/nikaia-project-tests 4.8G kept
Reviewed: 251183fde86c0063ca38f9c10f47091066aec17b37f04a949d142e315a86dfd5
Pushed: local 1fef4d80577cdf2ca99d9c982f53dd625ec09bca
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
