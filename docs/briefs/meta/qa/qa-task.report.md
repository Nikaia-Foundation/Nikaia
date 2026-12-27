Result: done
Tests: `scripts/unproved.nika -- --check` is current (compiler index 829); `nikaia test --both-settings --project tests/compiler --filter fields_default` gave 5 passed, 0 failed; clippy finished without failing; pre-push was green, with `expectations` at 1382 tests
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the call running fmt, clippy and pre-push together passed the 600 s foreground limit and had to finish in the background
Pushed: local 6e8e0990f4bfdd47e979417a43b537d5153eeeab
Commit: Read the argument of a field's `of` with a check, so the index ledger holds (#5883)
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs

> The red check is fixed and committed locally as `6e8e0990f4` (not pushed).
> 
> **Cause:** `2ecb9d95ce`, the fix for "A field's default with a text or bool fallback is typed in each turn" (#5883), added two `args[0]` reads in `check_core_ops.nika` that the prover couldn't prove. That took the compiler's unproved index count from the ledger's 829 to 831.
> 
> **Fix:** both now read with `args.get(0) ?? return false`. I didn't raise the ledger or change any test.
> 
> **Checked:**
> - The unproved check is current again at 829.
> - The five tests matching `fields_default` pass in both settings.
> - Clippy finished without failing.
> - Pre-push is green, including all 1382 expectation tests.
