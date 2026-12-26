Result: done
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs tests/compiler/tests/a_change_inside_a_statement_leaves_what_runs_after_it_proved.nika tests/compiler/tests/a_change_inside_a_statement_leaves_what_runs_after_it_proved.stdout
Commit: prover: a list moved into `Bytes` inside an argument keeps its length
Body: The fix for #5417 took `Bytes(v)` for a call that may change `v.len()`, so a precondition over the length of `f(Bytes(v))` was refused (NK1300). `v` is moved there and nothing reads it afterwards, so `prover_changed_by` counts `Bytes` with the callees that only read. WALK_VERSION 65.1: it only proves more. Red before: both `unsafe_follows_switches` tests of `--test it`.
Pushed: local 760ae7811b7c3369a2340ce2460c3cefae77b0d4
Tests: `it -- unsafe_follows_switches::` 2 passed; the extended program test passes at both settings and is refused on the unfixed compiler; pre-push green (expectations 1255, area-tests, walk-version), clippy green, lower-std fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: 0; target/nikaia-project-tests 3.4G, / 16G free
Reviewed: 92ebfcdbe576ba0ae11de641b825b220c1329ea36e6db725d73c2fa190e71cca
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
