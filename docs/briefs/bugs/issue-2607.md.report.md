Result: done
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lowered/keeps.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/nikaia.contracts tests/compiler/tests/a_text_option_read_with_coalesce_is_lent.nika tests/compiler/tests/a_text_option_read_with_coalesce_is_lent.stdout
Commit: A named `String?` option the body only reads with `??` is lent, as a nullable parameter is (ADR-282 D5)
Body: Cause traced: keeps_uses_of (keeps.nika) built the `options` set that coalesced_option reads (`p ?? e` reads p, ADR-views-v4 D2) from the positional args only, so a named option's `??` fell to classify's Coalesce arm and kept it; the checker then moved the name (check_core_call_options_handed_over, NK2105). Now nullable config entries join the set. Probe before: `fn maybe(x: i64; label: String? = null) -> String { return f"{label ?? "-"}{x}" }`, `let o = made()`, `println(maybe(1; label: o))`, `println(o)` gave NK2105 "passed as the option `label` of `maybe`, which keeps it"; now prints `own11` / `own1` (the same with a positional `label: String?`, which already printed this). Side effect: tests/compiler's ledger drops `keeps = ["m"]` for `OptionBeside::counted` (`let held = m ?? HashMap()`, only read), right by the same rule.
Fixes: #2607
Tests: new tests/compiler/tests/a_text_option_read_with_coalesce_is_lent (hole, let, `?.len()`, method option, default) failed on $NIKAIA_OLD with NK2105 on three of them, passes --both-settings; tests/compiler --filter option 74, keep 150, lent 140 all pass; a_package_method_option_keeps_the_text_of_a_map --both-settings pass; lower-std fixpoint changes only keeps.rs and lowered.rs; pre-push green
Gate: green
Deviation: none
Found: `?.bytes` on a `String?` keeps it, positional or option: `fn made() -> String { return f"own{1}" }` / `fn maybe(x: i64, label: String?) -> i64 { let n = label?.bytes.len() ?? 0` / ` return n + x }` / `fn main() throws { let o = made()` / `println(maybe(1, o))` / `println(o) }` gives NK2105 "passed to `maybe`, which keeps it" (the option form `label: String? = null`, `maybe(1; label: o)` gives NK2105 "passed as the option `label`"), expected `2`/`own1` as the body only reads it (ADR-282 D5, #1729); `label?.len() ?? 0` is lent today; suspected keeps.nika classify's `Expr::SafeField` arm, which keeps a parameter unless a_field_that_copies proves the field copies (a text's `bytes` is no declared field); check: make that arm lend a text option's `bytes` and see whether the lowering accepts it
Found: `?.bytes` on a `ref String?` parameter is NK1245: `fn maybe(x: i64, label: ref String?) -> i64 { let n = label?.bytes.len() ?? 0` / ` return n + x }` (with main as above) gives NK1245 "The compiler can't tell what type `label?.bytes` is" at `label?.bytes.len()`, besides NK1261 for the redundant `ref`; expected a type (`Bytes?` view) and `2`/`own1`; cause unknown, suspected the checker's safe-field typing of a text view option (check_core_*), check: `nikaia check` the snippet with `label: String?` vs `ref String?`
Needs: none
Changelog: A named `String?` option the body only reads with `??` (in a hole, a `let`, a method's option) is lent, so the name handed to it stays the caller's, as at a positional `String?` parameter.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests absent; / 15G free, 63% used; no new cache entry over 100 MB)
Reviewed: 0669c2ab7220cdc780fb5a5b30abd655265680314fedca829d12788ca3c8b985
Pushed: local ec494e3760f0c350c64ebe9ca9b98dd8da78a805
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
