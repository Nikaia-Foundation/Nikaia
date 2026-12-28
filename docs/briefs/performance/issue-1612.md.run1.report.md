Result: partial: the loss's issue number is not in the table yet (the driver files it from Found:); the rest of Done when holds
Files: benches/game/Cargo.toml benches/game/Cargo.lock benches/game/game.nika benches/game/n-body/rust-9.rs
Commit: benches/game: n-body counted against the fastest Rust entry, harness game.nika
Body: New benches/game/game.nika (run with `nikaia run`, a Nikaia program like benches/yaml/bench.nika; `-- NAME` runs one problem) holds the list of problems. For each it builds the Rust entry the way the game does (opt-level 3, one codegen unit, its target-cpu) and the Nikaia program at --cpu=x86-64 and x86-64-v3, each with overflow checks on and off. It checks that all of them print the same bytes, counts them with callgrind and prints the table with tokens. Rust #9 (the fastest Rust n-body, 2026-11-16) is copied unchanged into benches/game/n-body/rust-9.rs with its URL and licence link, built by benches/game/Cargo.toml (a workspace of its own). examples/n-body/src/main.nika is the game's algorithm and prints the same, so it is reused, not copied. Per step at 1M steps, checks on/off: Rust #9 196.4/196.4 instructions; Nikaia x86-64 410.4/410.5 (2.09x); Nikaia v3 326.4/326.5 (1.66x); mispredicted 0.008 everywhere; tokens Rust 1768, Nikaia 1057. Output is -0.169075164 / -0.169086185 for all six binaries.
Part: #1612, #1611
Pushed: local b063c560208805f8b514668de698e58a4b313556
Tests: built and ran `NIKAIA=target/fast/nikaia nikaia run benches/game/game.nika` twice: same output byte for byte, table above. `nikaia check` and `fmt --check` pass on game.nika. pre-push green with the files staged. No compiler change, so no fails-before run.
Gate: green
Deviation: the harness is game.nika, not game.sh (supervisor's note, CLAUDE.md Helper tools). Item 1: no copy of the Nikaia program in benches/game/n-body/; the harness reads examples/n-body/src/main.nika (the issue: reuse it if it is the game's algorithm). No second Nikaia version written for speed: the speed comes from float SIMD lanes, which Nikaia lacks (Found). #1611's text was not in my prompt; the table's columns follow benches/yaml.
Found: n-body loses 1.66x in instructions (x86-64-v3) to Rust #9. Cause from callgrind_annotate and objdump: every count is in main, with no checks left (1 branch per step). Nikaia's loop is LLVM's 2-lane SLP with vsqrtpd and vdivsd per pair. Rust #9 computes the 10 pair distances 4 lanes wide (__m256d, vhaddpd) and replaces sqrt and division with vrsqrtps plus a Newton step. Nikaia cannot say this: std::simd has no floating-point lanes, which ADR-377 §4 leaves undecided, and std has no approximate rsqrt. Probe: `let v: simd::Fixed[f64, 4] = simd::splat(1.0)` is refused (f64 is no lane type, spec Part I §simd). Needs a decision on f64/f32 lanes with + - * / and sqrt/rsqrt.
Needs: supervisor decision on floating-point lanes in std::simd (ADR-377 §4) for the n-body loss; the loss's issue number then goes into the #1611 table
Changelog: benches/game: n-body against the Benchmarks Game's fastest Rust entry. `nikaia run benches/game/game.nika` counts n-body (examples/n-body) against Rust #9 with callgrind, overflow checks on and off: 1.66x the instructions at x86-64-v3, 2.09x at x86-64, at 60 % of the tokens.
Issue: broke I3: the issue's frame (#1611: the table's columns, the harness) was not inlined, so the columns follow benches/yaml; wrong: names game.sh where CLAUDE.md wants Nikaia (the supervisor corrected it)
Owner: none
Friction: none
Disk freed: removed benches/game/target (a stray cargo build); target/game-bench 5 MB kept for reruns; target/nikaia-project-tests not created in this run; disk 28G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-16: accepted partial: the loss is #1806 (float lanes decided as ADR-377 D9, queued next); its number goes into the table with #1806's recount or #1611's README.
Needs: #1611
