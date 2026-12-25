Result: done
Files: crates/nikaia-compiler/src/calls.nika crates/nikaia-compiler/src/lowered/calls.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/an_uncaught_read_within_a_deadline_passes_its_timeout_on.nika tests/compiler/tests/an_uncaught_read_within_a_deadline_passes_its_timeout_on.stdin tests/compiler/tests/an_uncaught_read_within_a_deadline_passes_its_timeout_on.stdout tests/compiler/tests/known/an_uncaught_read_within_a_deadline_passes_its_timeout_on.nika tests/compiler/tests/known/an_uncaught_read_within_a_deadline_passes_its_timeout_on.stdin tests/compiler/tests/known/an_uncaught_read_within_a_deadline_passes_its_timeout_on.stdout
Commit: calls: a within: call reaches its X(within) entry for every analysis, so read_line(within:) throws TimedOut
Changelog: An uncaught `io::read_line(within:)` now passes `task::TimedOut` on: the throws, sync and panics walks resolve a `within:` call to its `X(within)` ledger entry as the checker does (ADR-external-waits-v1 D4), which removes an NK1343 in a function that let the call's errors pass.
Fixes: #3745
Reviewed: 08cb2ca90ce99c3af4be9bec7857885fb65e86bdf6deefa67c511a54afe27779
Pushed: local dd5a7df388130a5d9bfb2d5c36363b91307ce278
Body: Reproduced on HEAD d0b12c75d (both Found probes NK1343). Cause traced, as the issue suspected but one level down: `callee_of` in crates/nikaia-compiler/src/calls.nika (called by contracts/throws.rs `contribution` through sync.rs `reached`) resolved `io::read_line(within: d)` to the plain `io::read_line` entry, while the checker's `check_core_call_within_at` resolves it to `io::read_line(within)`; the new `callee_of_call` applies the same rule (ledger holds `{name}(within)`, the plain function has no `within` option). Known-defect test committed first, then moved by `nikaia test --known`. Note: sync.nika calls `callee_named` directly (lines 665, 1010) and still ignores `within:`; harmless while both entries pause alike.
Tests: probes a/b print `hello ada` (NK1343 on $NIKAIA_OLD); new test an_uncaught_read_within_a_deadline_passes_its_timeout_on failed on $NIKAIA_OLD (3 rustc errors) and passes --both-settings; --filter within_form, deadline (7), timed green; lower-std fixpoint clean; pre-push green incl. expectations (990 tests) and warnings; cargo test -p nikaia-compiler --lib calls:: ok.
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 1.5G, / 11G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
