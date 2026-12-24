Result: done
Files: tests/compiler/tests/corpus_shares_one_undecided_value_and_needs_no_tether.stdout
Commit: The corpus test records the refusals of benches/wasm's two library templates
Body: benches/wasm/nikaia/*/main.nika are templates that wasm.nika completes with a c-library manifest (and count.nika for vcf), so a check of each on its own is refused by design. The other fix of this run guards the unproved sites of rebuilds.nika (D36) and emit_contracts.nika; std and the runtime ledgers were already current.
Pushed: local 1a3c4d52a562a60b5c809a1387dc28ebe33c1be7
Tests: unproved.nika --check current (compiler index 985, overflow 1005); owned_version 2/2; tether 7/8 before the corpus re-record, then corpus_shares_one passes with --both-settings; it emit lower 133 passed; clippy; pre-push green
Gate: green
Deviation: the corpus expectation was not in the red steps (the round did not select it); it was red from the unpushed benches/wasm commit and the full suite would have run it
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 4f5f9940a0bc45d731f5e7ecc1d257b42fb937047fb17102158492b32251db5b
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
