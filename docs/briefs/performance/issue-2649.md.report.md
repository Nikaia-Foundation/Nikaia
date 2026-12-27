Result: partial
Files: docs/analysis-at-scale.md
Commit: analysis-at-scale.md: the per-file cut and the run it still needs
Body: c7cb73a1 adds `analysis_cost.nika --files [--sample N]`: on one thread (NIKAIA_LOWER_THREADS=1) it dumps callgrind after the ledger and after each check_tools_file, matches each dump to its file by lower-std's order (name, then most bytes first), and prints one row per file (lines, each analysis, rest, walk, walk per line) plus each analysis's instructions per line by quarters of the files by size; --sample N picks the smallest, the 5 largest and evenly spaced ranks; documented in docs/measuring.md; test analysis_cost_per_file_names_every_analysis. This commit names the tool in analysis-at-scale.md in place of "waits for a decision"; the table is not counted yet.
Part: #2649
Pushed: local 9fe994126504480b30b611c169823db373fac0e8
Tests: tests/compiler analysis_cost_names_every_analysis and analysis_cost_per_file_names_every_analysis ok; pre-push green (step 1)
Gate: green
Deviation: the table, the sample of 24 rows and the linear or superlinear verdict per analysis are not written: the single-thread callgrind run of lower-std --findings (2026-11-21, c4087853c) got SIGTERM after 6,926 s with only the ledger dump (131,179,660,271 Ir inside the walks) and no file's dump; natively the whole run takes 368 s on one thread
Found: `for line in fs::read_to_string(path, fs::Root::Anywhere).lines() { let (_, after) = line.split_once("=") ?? continue; trigger = after }` with `let mut trigger: String = ""`, then `return trigger` in `fn tally(path: String) -> String throws` gives NK1343 "Internal compiler error ... cannot return value referencing temporary value" on HEAD c4087853c (target/fast); it should give NK1105 (a view assigned to an owning String) the way `trigger = line.trim()` and `let pair = line.split_once("=") ?? continue; trigger = pair.1` do; suspected: the tuple `let` in check_binds.nika (tuple_let / a_tuple_part_is_lent) drops the view flag of a part of a view tuple, not traced
Needs: one detached run outside a builder's lifetime (hours): `nohup target/fast/nikaia run scripts/analysis_cost.nika -- --files --out target/analysis-cost/files.callgrind`, then `--files --read target/analysis-cost/files.callgrind --sample 24` and the full read for the quarters, into docs/analysis-at-scale.md
Changelog: none
Issue: meets I1-I13; the done-when underestimates the run: a whole-package callgrind does not fit a builder run, and the brief's "time per sampled file" fallback needs per-file timing that lower-std --findings lacks (adding it would be Rust)
Comment: #2649 The per-file mode is built (c7cb73a1, `analysis_cost.nika --files`); its callgrind run on one thread was stopped after 6,926 s, ledger only (131.2 G Ir in the walks), so it needs a detached run of several hours.
Friction: a detached setsid nohup valgrind child was killed with the builder at its end (SIGTERM at 6,926 s), so a run longer than the builder cannot be left running
Fact: Checker analyses | lower-std --findings single thread natively 368 s user (2026-11-21, c4087853c); under callgrind --toggle-collect=*check_walked_walk* the ledger alone took over 6,926 s, 131,179,660,271 Ir collected
Reviewed: 808408847df33f6ba58e04db764734da2120382381ca1f70d0eb3c9771831655
Disk freed: target/analysis-cost (~5 MB dumps) deleted; target/nikaia-project-tests 1.7G, / 8.5G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-21: accepted; the 6,926 s run was stopped by the supervisor (orphaned, blocking the driver), not by the builder's end; the detached run of the Needs line was started by the supervisor at 21:14 UTC into target/analysis-cost/files.callgrind, its table is written once it ends.
