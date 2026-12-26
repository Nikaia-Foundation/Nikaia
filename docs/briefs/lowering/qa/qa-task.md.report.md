Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs
Commit: checker: the fitted code of a run argument is read only where a parameter is
Body: `f5d6d44585` added an unguarded `expected[at]` in `check_core_args_other`, so `crates/nikaia-compiler/src` had one more unproved index than its ledger (970, ledger 969) and the short check `unproved --check` was red. The condition now asks `at < expected.len()`, as the neighbouring read does.
Pushed: local 980dabb6c4f14245ef346caded1eefa1b5a3047c
Tests: unproved --check green (compiler index 968, ledger 969); lower-std at its fixpoint; `code_that_does_less` both settings green; fmt, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: the session ended during the first build call; the red step's list names `project_check.nika overflow 35 (ledger 31)` as grown although the overflow total did not grow and it failed nothing
Disk freed: none (target/nikaia-project-tests 2.2G, 9.0G free)
Reviewed: 2c7ac51ef2dd20a30618c06fb60b7bd24dcc60c54ea31d235dcf37c8c3a93b68
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
