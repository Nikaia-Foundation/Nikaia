Result: done
Files: scripts/analysis_cost.nika tests/compiler/tests/analysis_cost_per_file_names_every_analysis.stdout docs/analysis-at-scale.md docs/measuring.md
Commit: analysis-at-scale.md: the per-file table and a verdict for each checker analysis
Body: The detached run's 276 dumps (files.callgrind.1-276, finished 00:59 UTC, not 00:18) hold one check_tools_file dump per file (274) plus the ledger's dump 1. `--read --sample 24` reads all 274 rows without a code change. analysis_cost.nika --files adds a third table: each analysis fitted by least squares as fixed + per line x lines, with the slope over the smaller and the larger half of the files. grouped() no longer writes a comma after a minus sign (`-,265`). Verdict: every analysis is linear in the file's lines (slopes flat from 440 lines up; bounds is 0 since --findings skips the unsigned-slot pass). A fixed 676 M per file (views 359 M, rest 321 M) is 61 % of the 305 G the file checks cost, and it grows with the package.
Fixes: #2649
Tests: analysis_cost_names_every_analysis ok; analysis_cost_per_file_names_every_analysis re-blessed (adds the fit table, whose header names every analysis); a re-read of the real dumps with --sample 24 gives the same output before and after the grouped() fix; pre-push green
Gate: green
Deviation: To build item 1 of the 2026-11-22 comment (a new --dump-after trigger inside infer_package_checked) was not built: check_tools_file already fires once per file (274 dumps), so the rows are the files' own checks; the ledger's walk (dump 1, 132.8 G) stays one sum
Found: perf, traced: each file's check re-derives package-wide facts, a fixed 676 M instructions per file (35-line sources.nika costs 742 M in its walk), so the file checks of lower-std --findings grow as files x package. In files.callgrind.275 (develop 9fe994126, `NIKAIA_LOWER_THREADS=1 valgrind --tool=callgrind --collect-atstart=no '--toggle-collect=*check_walked_walk*' '--dump-after=nikaia::sysroot::check_tools_file' target/fast/nikaia lower-std --findings`), the inclusive costs are views::result_package (views.nika, over every function in asked.own.functions) 214,641,186 and check_core_place_returned (check_core_stmt.nika, through check_core_returned_beside and names_in over the files beside) 210,317,706. They should be worked out once per package and shared by the 274 checks. no decision yet: whether to cache them per package or per ledger
Needs: none
Changelog: Analysis cost per file: `analysis_cost.nika --files` fits each checker analysis as a fixed cost per file plus a cost per line; `docs/analysis-at-scale.md` holds the table for the compiler's 274 files. Every analysis is linear in the lines. A fixed 676 M per file, from package-wide views and returned-place facts, makes up 61 % of the cost.
Issue: wrong I7: the 2026-11-22 comment said check_tools_file fires once only; the run had 274 such dumps (files.callgrind.2-275), and it was read at 00:18 while the run went on to 00:59
Owner: none
Comment: #1625 Item 3 (checker cost against lines) is measured in #2649: every analysis is linear in a file's lines, but a fixed 676 M per file (views result_package, check_core_place_returned) is 61 % of the file checks and grows with the package
Friction: none
Disk freed: none (target/nikaia-project-tests 1.7G, 8.4G free on /; no cache entry over 100 MB from this run)
Reviewed: 467162d435bd789cf3c0035684530a77c584e98c77944f0c9ae9a9d999d92880
Pushed: local 587d7cd0574a994cfa87c35546582df33bb9127a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
