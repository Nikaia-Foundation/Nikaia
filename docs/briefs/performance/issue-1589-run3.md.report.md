Result: partial
Files: crates/nikaia-std/src/index.rs crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/views.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/src/compiler/lowered/keeps.rs crates/nikaia-std/src/compiler/lowered/views.rs tests/compiler/tests/a_changed_cut_takes_its_source_text.nika tests/compiler/tests/a_changed_cut_takes_its_source_text.stdout tests/compiler/tests/a_source_read_after_its_changed_cut_is_refused.nika tests/compiler/tests/a_source_read_after_its_changed_cut_is_refused.stderr
Commit: A changed cut takes its source's text and changes it in that buffer
Part: #1589
Body: D2/D3 for index cuts: `let mut rest = line[a..b]` with `rest` grown (+=, s = s + .., f-string, a CHANGES method) takes `line`'s buffer, cut in place (truncate + drain); a later read of `line` is NK2105, a lent parameter is NK2302 (write `keep`), a view source is copied. Checker fact given_cuts; keeps.nika counts the cut as keeping its parameter; views.nika's result sources skip it. New Rust (approved for #1589): nikaia_std::index::{cut_span, GivenText (impls for Text, String, &T), given_cut}
Tests: a_changed_cut_takes_its_source_text (.stdout) and a_source_read_after_its_changed_cut_is_refused (.stderr) new, green --both-settings, both NK1343 on the unfixed binary; --filter cut 18, changed 26, grow 8, keep 105 green --both-settings; nikaia-std --lib index:: ok; clippy, cargo fmt, pre-push green; lower-std fixpoint holds
Gate: green
Deviation: none
Found: a value moved while a view of it is still read later draws NK1343 instead of a refusal: `struct Box { s: String }` / `fn moved(keep line: String) -> String { let m = line.find(";") ?? return line; let head = line[..m]; let b = Box { s: line }; return f"{head}|{b.s}" }` / `fn main() throws { println(moved(f"Hamburg;{12}")) }` gives NK1343 "Rustc output: cannot move out of `line` because it is borrowed" on HEAD and on the old binary; it should be refused by the checker (Part II, a view lives no longer than its source); the same shape with a changed cut (`let head = line[..m]; let mut rest = line[m..]; rest += "!"; return f"{head}|{rest}"`) now draws the same NK1343 (the old binary gave NK1104); cause suspected in check_takes.nika hands_over_path_of, which does not ask whether a view of the name is still live (settle: trace it on the probe)
Needs: none
Changelog: A cut that is changed reuses its text's buffer: `let mut rest = line[m..]; rest += "!"` cuts `line` down in place instead of copying, and a later read of `line` is refused as a use of a value given away (ADR-text-reuse-1 D2, D3).
Issue: #1589 items left: the trim form (`let mut rest = line.trim(); rest += "?"` still NK1343 "+= cannot be applied to &str", because text_tiers infers the result tier as a view), the `.clone()` help in D3's NK2302 for a lent source, D2's shrink where the cut escapes, D5 ledger and LSP hint, D4's `let y = x.replace(..)` with x dead, a chain ending in `replacen`, the before/after measurement
Owner: none
Comment: #1589 Run 3: a grown index cut now takes its source's buffer (D2), with NK2105 for a later read and NK2302 for a lent parameter (D3); trims, D5, the shrink and the measurement are still open.
Friction: in keeps.nika and check_keep_marks.nika the old binary's keeps inference marked the `indexes` parameter kept (NK2105 "keeps it") as soon as the new code called a helper with `context` or wrote `(context.types.get(name) ?? "") == "String"`; I dropped that type check rather than chase it
Disk freed: nothing deleted; target/nikaia-project-tests 1.8G; / 13G free; no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: e944a020b138f6cd5ce0c85880ce36f857acabd3aaef31191114cacc50c79812
Pushed: local 45ed28d88139c37eb3403e3bfa807edb17f2d222
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
