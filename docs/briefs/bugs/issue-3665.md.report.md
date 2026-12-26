Result: done
Files: crates/nikaia-compiler/src/type_rules.nika crates/nikaia-compiler/src/lowered/type_rules.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_field_handed_to_println_keeps_the_type_rule.nika tests/compiler/tests/a_field_handed_to_println_keeps_the_type_rule.stdout
Commit: A field handed to println, print, eprintln or eprint leaves the type's rule a fact (ADR-369 D2, D3)
Body: `tr_changed_outside` marked every argument of a call whose callee is not a free function of the file as changed; the print builtins only read what they are handed, so the new `tr_prints` skips their arguments (a file's own function of that name still goes through `tr_readers_of`). Other std free functions stay marked: the walk runs right after the parse with no std signatures, and some take `mut` parameters (std.contracts), so marking them loses a proof, never a check.
Fixes: #3665
Pushed: local ece8d35f54cf540bb955d4fb41724284f5210a01
Tests: new a_field_handed_to_println_keeps_the_type_rule (both settings) passes; on $NIKAIA_OLD it fails with NK1300 `assert(self.mask < 1024)` is not proved; --filter type_rule 10 passed, --filter rule_stays 2 passed; pre-push green incl. expectations (967 tests); clippy and fmt clean; lower-std fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A field handed to `println`, `print`, `eprintln` or `eprint` no longer takes its type's rule out of the facts at the type's methods (ADR-369 D3): such a print made a provable claim an NK1300.
Issue: complete
Owner: none
Comment: none
Friction: `nikaia fmt` of type_rules.nika rewrote 66 unrelated lines (pre-#2976 shape, #4100); restored the file to HEAD plus my hunks by script.
Disk freed: none (cache 765M, disk 43G free, no new entry over 100 MB)
Reviewed: 9923e8e2a13b7b7596fe63ab2a151f9b785f31a1ef2c869a228a6dd73186dafb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
