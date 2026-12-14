Result: done
Files: benches/hello/bench.nika benches/hello/hello.nika benches/hello/hello.py benches/hello/README.md
Commit: benches/hello: Hello World's start counted in four ways against Python's, the warm run attributed
Body: bench.nika counts (callgrind, children traced, a dump before each exec, the fork copies left out, valgrind's lines to per-process logs) the built binary 0.51 M, warm `nikaia run` 50.2 M (1.24x Python's 40.4 M), an edit with the Rust unchanged 310 M, one changing it 698 M and a new file 638 M; the README attributes the warm run (no rustc child; program 40.9 M of which 98.9 % is ld.so binding the prefer-dynamic debug run bundle and libstd; nikaia 9.3 M, 67 % the std source-tree fingerprint walk of comptime_run::run_bundle) and names what keys the run entry, the run record and the slot
Fixes: #860
Tests: bench run 2026-11-21 on target/fast built from c5c2c38a5: every row prints Python's 11 bytes, nothing on stderr; pre-push green; no compiler change, so no suite tests touched
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Benchmarks: `benches/hello/` counts Hello World's start: built binary 0.01x Python, warm `nikaia run` 1.24x, after an edit 7.7x (Rust unchanged) to 17.3x, a new file 15.8x
Issue: wrong I7: the issue says every start asks `rustc --version` (orchestrator::project::rustc_version); callgrind with children traced shows no rustc child on the warm path, the version is read from a held stamp (comptime_run::rustc_version, 0.23 M)
Owner: none
Comment: #2529 the warm run starts no rustc child (callgrind, children traced, 2026-11-21, c5c2c38a5): already built by "nikaia run: a built program's run asks rustc for no version (the held answer, #2151)" c54e7174b; benches/hello/README.md
Comment: #2530 the warm run neither reads nor checks the file (run record lookup 0.15 M of nikaia's 9.3 M): already built by "nikaia run: an unchanged file runs again from the record of its last run" 4f2c15cf4
Comment: #2532 warm run 2026-11-21: the program's 40.9 M is 98.9 % ld.so (_dl_relocate_object, _dl_lookup_symbol_x) binding the prefer-dynamic debug libnikaia_run_bundle.so and libstd (static `nikaia build` binary 0.51 M); nikaia's 9.3 M is 6.24 M comptime_bundle_run_fingerprint walking std's source tree (read_dir, metadata, sorting paths), 1.31 M clap
Friction: valgrind's banner on stderr reached the linker inside rustc, which made a "linker stderr" warning that nikaia lowered again and stored in the slot (+300 M per row) until `--log-file` and clearing the bench's cache entries; a Python edit of my own file cut main out once
Disk freed: target/hello-bench removed; target/nikaia-project-tests 1.6G, / 8.0G free of 252G, no new cache entry over 100 MB
Reviewed: 67822852c7df3995852e3b27de3e43bf3ef801a9b17cf5a9a8384b597928acbd
Pushed: local b9d8db0058fa4bfd5fe437d2aafb48c209804e5d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
