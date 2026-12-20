Result: done
Files: crates/nikaia-compiler/src/bounds_reasons.nika crates/nikaia-compiler/src/bounds_report.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_reasons.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: The --bounds report finds a site's statement through an index built once per function
Body: The last quadratic part of #3768: for each checked site, `blocked_operation`/`blocked_index` -> `binding_named`/`binding_lacks` -> `binding_reason`/`lacks_in` -> `scope_of` walked the whole body with allocating visitors (`holds_site`, `statement_holds`) to find the statement holding the site. `site_holders` (bounds_reasons.nika) now maps every node id of a function's body to its top-level statement once, in `bounds_report_function` (`BoundsReportWalk.holders`); `scope_of`, `binding_reason` and `lacks_in` take that statement (`at`, -2 inside a nested block, where they walk as before). Same reasons; the compiler's nikaia.proofs gained the new code's questions (lower-std). `WALK_VERSION` 1.1 -> 1.2 (ADR-prover-loops-v1 D19, pre-push walk-version): the change touches bounds_* files but proves the same, so `y`.
Fixes: #3768
Tests: callgrind (warm walk cache; the first run after the WALK_VERSION raise counted 257.0/329.4/514.0 M, cold) `check --bounds rN.nika` (N lines `s = s + k`), fast profile: HEAD 0410e8436 239.5/329.4/583.6 M at N=64/128/256 (1.40 M, 1.99 M per added line); after 159.3/216.6/370.6 M (0.90 M, 1.20 M per added line); output of rN identical. check --bounds on scripts/drive.nika and scripts/gate.nika byte-identical to $NIKAIA_OLD. nikaia test --project tests/compiler, every test with a .bounds file plus bounds_sum_chain and unproved_checks_*: 306 of 306 passed. cargo clippy --all-targets -D warnings clean, cargo fmt clean, pre-push green (expectations 895 tests, walk-version).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Faster `check --bounds` on long functions: the report of why a check stayed finds each site's statement through an index built once per function, not by walking the body per site (chain of 256 additions: 584 M to 371 M instructions).
Issue: broke I7: the issue's suspected cause (the walk's growing term) was right but only one of five quadratic parts; the last, the report's per-site body walk in bounds_reasons.nika, was named by the first run's comment and fixed here; broke I11: Files and limits did not name bounds_reasons.nika or bounds_report.nika
Comment: none
Friction: `nikaia fmt` still re-indents other lines' continuation-`if` bodies in bounds_reasons.nika and bounds_report.nika (`if a\n\t\t\t&& b {` bodies), so I hand-formatted only my lines
Disk freed: callgrind outputs in the scratchpad; target/nikaia-project-tests 486M, / 36G free
Reviewed: 134ff0da91b716b2c7155332e634c4cb5e27121dc88a568e6bac5aa086538172
Pushed: local 99295d73c1db1d29a2fb7fb597f654c9db39cbda
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
