Result: done
Files: crates/nikaia-std/src/compiler/comptime_bundle.nika crates/nikaia-std/src/compiler/comptime_driver.nika crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_bundle.rs crates/nikaia-std/src/compiler/lowered/comptime_driver.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/grammar_run.rs tests/compiler/tests/a_comptime_beside_a_socket_builds.nika tests/compiler/tests/a_comptime_beside_a_socket_builds.stderr tests/compiler/tests/a_comptime_beside_a_socket_builds.stdout tests/compiler/tests/a_comptime_bundle_holds_no_network_crates.nika tests/compiler/tests/a_comptime_bundle_holds_no_network_crates.stderr tests/compiler/tests/a_comptime_bundle_holds_no_network_crates.stdout
Commit: The build-time bundle takes std without sockets; the build-time program leaves out what names them
Body: Redoes the reverted bundle change (99ab826a0). The build-time bundle's manifest asks for nikaia-std with default-features = false, features = ["reentrancy-check"] (cr_bundle_manifest, whole_std false for BuildTime, true for Run). After the D2 check, comptime_computed now cuts each unit with comptime_drop_unbuilt (comptime_tree.nika, host drop_unbuilt in comptime_run.rs, which also clears derived_checked). The cut drops every item whose body, signature, fields or variants name `net`, plus impls of dropped types and trait impls that lost a method. comptime_reach (a fixpoint from the value's names) keeps any name the value reaches. Grammar runs cut their units the same way (without_unbuilt in grammar_run.rs). Fresh bundle: 55 rlibs, none of the five network crates (old binary: 75 rlibs, 5 of them network crates). A program's own build keeps the whole std.
Fixes: #2152
Tests: comptime tests in tests/compiler (25, --both-settings, includes both new tests) ok; --filter grammar 79 ok; it text_tiers::the_http_example_without_ref_ 2 ok (the revert's case); new a_comptime_bundle_holds_no_network_crates fails on the old binary (75 rlibs, 5 network crates); new a_comptime_beside_a_socket_builds passes on the old binary (whole std) and fails without the cut per the revert 99ab826a0 (examples/http NK1127); clippy, fmt, lower-std fixpoint clean
Gate: green
Deviation: none
Found: A struct with a `net::Connection` field fails to build on a plain `nikaia run` (no comptime involved), with rustc "the trait bound `Connection: Clone` is not satisfied" at `struct Peer {` (NK bug message: "the checker accepted it, and Rust refused the code it became"). It should build: the checker accepts it. Probe: `use std::net` / `struct Peer { connection: net::Connection, sent: i64, }` / `impl Peer { fn greet(mut self) throws { self.connection.write("hello"); self.sent = self.sent + 1 } }` / `fn main() throws { println("x") }`. Cause suspected: the struct lowering always writes `#[derive(Debug, Clone)]` (seen in the generated main.rs); settle it by checking where the struct's derive list is chosen.
Needs: none
Changelog: Faster first comptime: the build-time bundle a `comptime` links against leaves out std's sockets and TLS (rustls, ring, rustls-native-certs, polled, file-ring), 55 rlibs instead of 75; the program that computes a value leaves out what names `std::net`, so a file that uses sockets still computes its comptime values.
Issue: meets docs/issues.md: To build and Done when were checkable; item 4 waits on the ADR-321 D3 decision as the issue says
Owner: none
Comment: #2152 Item 3 redone: the bundle has 55 rlibs and no network crates, and items naming `net` are cut from the build-time program after the D2 check, so examples/http builds (the revert's case). Item 4 still waits for ADR-321 D3.
Friction: none
Disk freed: none (cache 1.8G, / 12G free of 252G; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 4f7cda16160a8633159e8f880e5051740f3666e0e37b4f6d8b141b5aa71c30cb
Pushed: local 6d8bd91f269863222ad93937a1636a3524770dcc
