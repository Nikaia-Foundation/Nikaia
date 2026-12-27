Result: done
Files: crates/nikaia-std/src/compiler/comptime_driver.nika crates/nikaia-std/src/compiler/comptime_bundle.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_bundle.rs crates/nikaia-std/src/compiler/lowered/comptime_driver.rs tests/compiler/tests/a_comptime_bundle_holds_no_network_crates.nika tests/compiler/tests/a_comptime_bundle_holds_no_network_crates.stderr tests/compiler/tests/a_comptime_bundle_holds_no_network_crates.stdout
Commit: The build-time bundle takes std without sockets, TLS and the file ring
Body: 2cdfc536 (item 2, Part #2152): std's default feature async-io carries polled, rustls, rustls-native-certs and file-ring; net, tls, the readiness poller, the io_uring ring and ReadFailed's socket downcasts are cfg-gated on it (added Rust, for #557/#125: the cfg gates in rt/mod.rs, error.rs and lib.rs, plus one features line in project.rs so that a program declining the re-entrancy check keeps its whole std). 31989371 (item 3): the BuildTime bundle names nikaia-std with default-features=false, features=["reentrancy-check"]; the Run flavour and program builds keep the whole std. Item 1, gated (unreachable, ADR-321 D2 no I/O in initialisers): polled, rustls+ring, rustls-native-certs, file-ring. Kept (reachable): rayon (par folds), regex-automata (Regex), unicode-segmentation/normalization (text), hashbrown, memchr, the in-tree unsafe helper crates, child-usage (process::run; gating process cascades), c-text/c-boundary (foreign), winnow/winnow-grammar. Fresh workshop (nikaia check of one comptime, empty NIKAIA_CACHE_DIR): rlibs 75 -> 55, cache 371M -> 278M, libnikaia_bundle.so 26M -> 16M.
Fixes: #2152
Reviewed: 62a6188aee894be603b1f68ad888e085adef21e7ebe2e583c992e1ad78702897
Pushed: local 319893717c99999817168c6dfe62da3f93b5bba4
Tests: tests/compiler, filters comptime and the two new tests: 23 passed, 0 failed; the old binary's fresh cache held libfile_ring, libpolled, libring, librustls and librustls_native_certs among 75 rlibs, so the bundle test fails there; nikaia-std --lib rt:: 39 and error:: 18 passed, and --no-default-features --lib 133 passed; it reentrancy_switch:: 5 passed; clippy -D warnings clean with and without the feature; pre-push green; a reentrancy-check="no" program using net::listen builds with features=["async-io"] and runs
Gate: green
Deviation: item 4 not built: it waits for the ADR-321 D3 decision (no decision yet), as the issue says
Found: none
Needs: none
Changelog: A comptime's build-time bundle is built without std's sockets, TLS and file ring (new default feature async-io): a fresh workshop compiles 55 rlibs instead of 75, its cache is 278M instead of 371M, and a program's own build keeps the whole std.
Issue: complete; Done when held, except the instruction count it asks for, which could not be taken under callgrind
Owner: none
Comment: none
Friction: callgrind of `nikaia check main.nika` on an empty NIKAIA_CACHE_DIR (both the old and the new binary, stdin closed) hangs with 2 s of CPU after 10-37 min and ignores SIGTERM, while the same check without valgrind finishes in under a minute; suspected: io_uring or the readiness poller, which valgrind does not model; so the fresh-workshop instruction count is not reported, only sizes
Disk freed: target/nikaia-project-tests 2.0G, / 4.1G free (90% used); no new cache entries over 100 MB; scratch caches removed
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
