Result: done
Files: crates/nikaia-compiler/src/check_spread.nika crates/nikaia-compiler/src/spread.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_spread.rs crates/nikaia-compiler/src/lowered/spread.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/nikaia.unproved
Commit: compiler: the six sums of the call spread saturate, so no new overflow check is left unproved
Body: The short check was red on `scripts/unproved.nika -- --check`: 2be197b018 (tuple spread) added six unproved overflow sites in `check_spread.nika` and `spread.nika`. All six are sums or counters of arguments and tuple widths; they use `saturating_add`. The compiler's ledger is refreshed lower, to overflow 1001.
Pushed: local 58f838059a877740ac81c75d70263f203ee4225d
Tests: unproved ratchet current; 10 `call_spread_*` programs pass at both settings; clippy clean; pre-push green (expectations 1035 tests, no warnings above the census).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: a08c9bf8f6a74b6ddeca2293c90c00db5f78d538950dff356e214bd8b36c32c7
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
