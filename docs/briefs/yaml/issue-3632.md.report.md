Result: done
Files: see step reports (issue-3632.md.step1/2/3.report.md)
Commit: 6a279455 known defect; 460fde84 the fix (Fixes #3632); 3475fac1 the += defect found on the way
Body: Cause traced as the issue says: the text tiers copy a grown view of a let mut (#3135), but buffers.nika made_here did not count the local as a buffer of its frame. Now text_tiers records those lets (TextTiers.grown_lets), passed through Parsed.grown_lets (parser/mod.rs, text_tiers.rs, contracts/keep.rs: existing Rust adapters, plumbing only) to BufferAsk.grown; made_here makes them String buffers; emit_stmt's keep put copies the view into a String, like its later put_viewed(format!(..)). Issue probe now prints `1 1`, and so do the `full = p + full` form and the `let mut full = s.trim()` form. Second commit: views.nika rsrc_block bound `s += w` to w's reach, so an owned f-string grown by += and handed back drew a false NK2302; it now rebinds only on a plain assignment. Running `nikaia test --known` also moved the known tests of #2868, #3394 and two struct-literal tests into tests/, because they pass now. I put them back as HEAD has them: none of them is mine.
Fixes: #3632
Pushed: local 3475fac1
Tests: fails-before: the issue probe (NK1343) and the += test (NK2302) on HEAD's binary; after: known test moved, a_text_grown_by_plus_equals_holds_no_view_of_what_it_appends green; both settings: --filter grown/given/grow/keep/kept/tether/view/append all green (a_found_rule_holds_while_derived_claims_grow_over_many_methods failed once with "the settings disagree" and passed on rerun, flaky); it views+text_tiers:: 138 ok; clippy, pre-push incl. expectations (820) green; lower-std fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `let mut` bound to a view of text, grown (f-string, `+`, a trim cut) and handed back as a view, now lives in the caller's keep, where rustc used to refuse it (NK1343); text grown with `+=` and handed back is no longer refused as a view of what was appended (NK2302).
Issue: complete
Comment: #2868 `nikaia test --known` passes its known test on develop at 6a279455: it can be moved into tests/ and closed
Comment: #3394 `nikaia test --known` passes its known test on develop at 6a279455: it can be moved into tests/ and closed
Friction: `nikaia test --known` moves every passing known test, other issues' too, so a run must put the others back by hand
Disk freed: none; target/nikaia-project-tests 4.2G, / 4.1G free (90%), no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
