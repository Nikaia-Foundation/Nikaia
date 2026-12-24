Result: done
Files: crates/nikaia-compiler/src/proofs_answers.nika crates/nikaia-compiler/src/check_reflect_fn.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/proofs_answers.rs crates/nikaia-compiler/src/lowered/check_reflect_fn.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia/src/nikaia.proofs packages/logic/nikaia.proofs packages/parser-generator/nikaia.proofs tests/build-time/nikaia.proofs tests/compiler/nikaia.proofs tests/language/nikaia.proofs tests/compiler/tests/a_stale_log_searched_on_a_worker_replaces_the_one_read.nika tests/compiler/tests/a_stale_log_searched_on_a_worker_replaces_the_one_read.stdout
Commit: proofs: an entry searched again on a worker replaces the stale one, so --locked takes the file the build wrote
Body: ledgers --check was red: saved proof logs no longer checked (the Tseitin gates are shared now), every build searched them again, and the worker merge dropped the new entry. Also removes a `use winnow_grammar` that stopped `nikaia check` of the compiler's sources.
Pushed: local d783dc60dbc9ea29e40cef16eab6bb5b91f2268a
Tests: the new test fails on the unfixed lowering; ledgers --check 28 current; it proofs/prover/ledger/lowered_digest 79 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Proofs: an entry that no longer checks is replaced by the one a parallel pass finds, so `--locked` accepts the file `build` wrote
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 1a4b4243bf71d9b8bf562918f4c950410014d042befefe6bd080303b6e6bdac5
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
