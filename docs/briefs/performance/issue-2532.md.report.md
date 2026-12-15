Result: done
Files: crates/nikaia-std/src/compiler/comptime_bundle.nika crates/nikaia-std/src/compiler/lowered/comptime_bundle.rs crates/nikaia-std/src/compiler/lowered.rs benches/hello/bench.nika benches/hello/README.md
Commit: Hello World below Python: the run bundle linked -Bsymbolic-functions, release and C rows, the pass table
Body: comptime_bundle_bundle_of links the shared run bundle with -Wl,-Bsymbolic-functions on *-linux triples: 25,691 GLOB_DAT lookups at each program start become 470, so a warm `nikaia run` program starts in 2.5 M, down from 43 M (whole warm run 11.8 M, 0.29 of Python). bench.nika adds a release build row (opt-level 3, fat LTO, 0.44 M) and a C `puts` floor (0.24 M). The README gives the table, the pass table (1 and 2 pass; 3a 6.75, 3b 16.42, 4 17.72 do not) and where each scenario's instructions go. Older compiler binaries link the shared bundle without the flag, so it relinks once per switch until they are rebuilt.
Fixes: #2532
Tests: bench.nika ran in full on target/fast (fbdea3925 + change), every row prints Python's 11 bytes; lower-std fixpoint clean; cargo build --profile fast clean; pre-push green
Gate: green
Deviation: none
Found: a String moved into a `let`-bound list literal and then used again is not refused but lowers to code rustc rejects (NK1343 ×2: "mismatched types ... consider removing the borrow", expected `List<Text>` found `List<EitherText>`), target/fast/nikaia at fbdea3925 with `nikaia run`: `use std::process` / `fn who() -> String { let mut s = String(); s.push_str("hi"); return s }` / `fn main() throws { let t = who(); let args: Vec[String] = ["-c", t]; let r = process::run("echo", args); print(r.stdout); println(t) }`, which should draw NK2105 "You're using `t` again, but it was put into a list", as the inline `process::run("echo", ["-c", t])` and `args.push(t)` forms do; it fails with `[t]`, `["-c", t]` and `[t, "-c"]` when the list goes to a call that keeps it, and passes when the list is not kept or t is not used again; cause suspected in the checker's move tracking for let-bound list literals or text_tiers.nika tier_let (check: does the move set record t after the `let`)
Needs: none
Changelog: Hello World starts below Python: a warm `nikaia run` costs 0.29 of Python's start (it was 1.24), since the run bundle binds its own calls at link time (-Bsymbolic-functions) instead of 25,691 loader lookups per start; a built binary costs 0.01 of it; benches/hello adds a release row, a C floor and a pass table, and its README explains what an edit (6.75 to 16.42 of Python) and a new file (17.72) cost
Issue: broke I9: To build item 2 asks the builder to open an issue for each step scenarios 3 and 4 need, which takes GitHub; the steps are in the Comment lines
Owner: none
Comment: #2532 Proposed step (scenario 3a, 43 % of the front end): bounds::proven_taken calls prove::condition 86 times, and each one parses its condition as a whole program through parser::parse_to_ast and text_tiers::refine_with, about 1.3 M each and 116 M of nikaia's 269 M; parse the condition as an expression, or keep the proofs across runs keyed by the source. Measured 2026-11-21, fbdea3925.
Comment: #2532 Proposed step (scenario 2, 67 % of nikaia's 9.3 M warm run): comptime_run::run_bundle's fingerprint runs read_dir and metadata over all of std's source tree, then sorts the paths, on every run (6.24 M); a stamp keyed on the toolchain binary would skip the walk. Measured 2026-11-21, fbdea3925.
Comment: #2532 Proposed step (scenarios 3b and 4): rustc compiles the changed program in 328 M (383 M with no incremental state), and rust-lld links it against the 30k-symbol debug bundle in 54 M; this floor sits above Python while rustc compiles each changed program, so what can come down is the link and the front end. Measured 2026-11-21, fbdea3925.
Friction: none
Disk freed: 1.1 GB scratch (tgt, rel); target/nikaia-project-tests 1.6G, / 9.7G free, no new cache entry over 100 MB
Reviewed: 68da83685787ead91c19d3bc7f30964192bb55215712c51bd7e5400057c50a4c
Pushed: local f9614d2efdf03a2c5b951eebce19a53f1ae71f63
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
