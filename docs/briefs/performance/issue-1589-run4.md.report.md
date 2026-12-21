Result: partial
Files: crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/check_keep_marks.nika crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/check_keep_marks.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs tests/compiler/tests/a_source_read_after_its_changed_cut_is_refused.stderr tests/compiler/tests/a_changed_trim_takes_its_source_text.nika tests/compiler/tests/a_changed_trim_takes_its_source_text.stdout tests/compiler/tests/a_source_read_after_its_changed_trim_is_refused.nika tests/compiler/tests/a_source_read_after_its_changed_trim_is_refused.stderr
Commit: A changed trim takes its source's text too, and NK2302 offers the copy
Part: #1589
Body: D2 for the trims: `let mut rest = line.trim()` (trim, trim_start, trim_end and their _matches forms) with `rest` grown takes `line`'s buffer through the existing given_cut (given_cut_source in check_function.nika knows them, so the checker, keeps.nika, views.nika and the emitter follow); text_tiers.nika's tier_statement binds such a grown cut as owned text (TierWalk.grown), which ends the NK1104 / NK1343 "+= cannot be applied to &str". D3: NK2302 for a lent source changed through a cut now also offers the copy (keep_marks_help in check_keep_marks.nika). No hand-written Rust in this commit.
Tests: a_changed_trim_takes_its_source_text (.stdout) and a_source_read_after_its_changed_trim_is_refused (.stderr) new, both fail on the unfixed binary (NK1343, NK1171, NK1105); a_source_read_after_its_changed_cut_is_refused.stderr re-blessed (the help); --both-settings --filter cut/trim/grow/keep/changed/text_tier/given 190 green (18 shown "settings disagree" in the first run, all 18 green re-run alone); it text_tiers:: views_handed_back:: 61 ok; pre-push green; cargo fmt clean; lower-std fixpoint holds
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A trimmed text that is changed reuses its buffer too: `let mut rest = line.trim(); rest += "?"` trims `line` in place instead of failing to build, and NK2302 on a lent parameter now offers `.clone()` beside `keep` (ADR-text-reuse-1 D2, D3).
Issue: broke I7: the issue named the NK1343 of step 3 as the cut's lowering; for the trims it was the text tiers typing the grown let as a view
Owner: none
Comment: #1589 Run 4: a changed trim now takes its source's buffer as a changed index cut does, and NK2302 for a lent source offers `.clone()`. Left: D2 for a cut pushed or kept in an owned slot (`all.push(line[m + 1..])` is NK1102 today), the shrink where the cut escapes, D4's `let y = x.replace(..)` with x dead and a chain ending in `replacen`, D5 (ledger and LSP), the measurement.
Friction: the first --both-settings run showed 18 tests "settings disagree" with no binary change during it (target/fast/nikaia untouched since the build); all 18 passed re-run alone
Disk freed: none (cache 1.9G, / 9.6G free, no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: deb47805d07c1e58632300ba5e17e089c349685804fde5143aa944df65894f60
Pushed: local c3125c0ca459dedcef35e38e67e7326ae305d376
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
