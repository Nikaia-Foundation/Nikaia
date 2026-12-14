Result: partial: committed run4's D2 work (find/rfind give text::Match, split_at(Pos), the migrated find sites) and D7 (here/span over text); still to build: D4 forward/back with NK1285 and the tracking of a Pos's text (items 3 and 4: NK1214 for another text's Pos, NK1284, D8 dropping the boundary check), removing text [..] (item 2), the remaining migration and tests of item 7/8, and the item 9 measurement of the cut by Pos
Files: see the two commits
Commit: A text search gives a text::Match: find(needle; from: Pos) and rfind, split_at(Pos), and the find sites migrated (ADR-374 D2, D3); A grammar over text hands out positions of its input: here is a text::Pos, span(p) a text::Match (ADR-374 D7)
Body: Step 1 is run4's uncommitted diff, made green and committed whole except docs/tokenspeed.md, which is not this lane's. It includes a checker fix, check_fields a_safe_reach: `?.` over a field whose type a ledger says copies gives the value (`m?.end` is a `text::Pos?`), tested by a_safe_field_of_a_std_type_that_copies_is_copied. Rust added for #557/#125: text_pos.rs find/find_first/rfind/split_at and memchr for one-byte needles in search.rs (both run4's), and grammar.rs position/matched (step 2), all std runtime below the language. Step 2 checks grammars after the other items, so the call sites have recorded the input kind (facts.text_grammars beside bytes_grammars); a grammar entered with a Bytes only keeps u32/Span; a rule head's text::Match gets the input lifetime 'a.
Pushed: local 5789ca2a (step 2), local 56232d4a (step 1)
Tests: 110 touched tests/compiler programs at --both-settings green (every changed test, every unmodified test calling text find, every script test of the changed scripts); tests/language 404, tests/build-time 41, packages/logic 50, packages/yaml 36 green; it expressions/indexing/seq_reductions/slices/text_find/text_positions/text_views 90 green, it grammar 95 green; specification EXPECTED.txt re-recorded (block 24: NK1245 to NK1171, `.forward` unbuilt); all 85 grammar_* programs at --both-settings and 17 other programs that declare a grammar green; lower-std fixpoint holds; clippy and pre-push green; the 2 new grammar tests fail on the before binary (NK1187 refusal, missing .stdout/.stderr)
Gate: green
Deviation: the Done-when measurement (item 9) not made in this run; step 1's commit has no callgrind figure (an earlier run measured Cursor.until at 142 instructions a row against 175 for bytes[k..<e].text())
Found: none
Needs: none
Changelog: Text `find`/`rfind` give a `text::Match?` and `split_at` takes a `text::Pos` (ADR-374 D2, D3); over text a grammar's `here` is a `text::Pos` and `span(p)` a `text::Match` of the input (D7), and a grammar writing either that is entered with both text and a Bytes is refused with NK1187.
Issue: broke I8: still far over one run; D4 and the tracking of item 4 together are a run of their own, the item-2 removal of text [..] and the item-9 measurement are each another
Owner: none
Comment: #2410 D2 (text find gives a text::Match, commit "A text search gives a text::Match...") and D7 (a grammar over text hands out text::Pos/text::Match, commit "A grammar over text hands out positions...") are built; D4 Pos.forward(bytes:) is still open under #743
Friction: none
Disk freed: none; target/nikaia-project-tests 2.2G, disk 14G free; new entries over 100 MB: rlib/df8b… 586 MB, yaml-facade/debug 897 MB, build-time/df8b… 419 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-11-20: accepted (partial); D2 and D7 pushed in a5e78cb0, D4 follows as `#743 run6`, queued after `#2410 run3`
