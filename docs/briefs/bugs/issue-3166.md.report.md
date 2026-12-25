Result: done
Files: crates/nikaia-std/src/compiler/views.nika crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/compiler/lowered/emit_function.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/text_match_parameter_cut.nika tests/compiler/tests/text_match_parameter_cut.stdout
Commit: A text::Match parameter cut in its text is accepted
Body: views.nika rsrc_library_position: a cut at a library type's text::Pos field (m.start, m.end) is a view of the text alone, not of the by-value Match (ADR-text-positions-v3 D1, D3, D10); emit_function.nika emit_fn_a_match_by_value counts a by-value text::Match among the lowered views, so the signature names 'r on the text and the result (Match<'s> has a lifetime of its own; elision refused it, NK1343).
Fixes: #3166
Tests: new text_match_parameter_cut (--both-settings ok; on the unfixed compiler NK2302 on after_match); --filter position 24 ok, --filter match 70 ok; lower-std fixpoint md5 unchanged; clippy, fmt clean
Gate: green
Deviation: none
Found: `use std::text` `fn opt(t: String, m: text::Pos?) -> String { let k = m ?? return t; return t.after(k) }` gives NK1104 "You're returning a view of a `String`, but the function is declared to return a `String` of its own" at `return t.after(k)` (same with `m: text::Match?` and `k.end`), on HEAD and on the old binary; it should be accepted as a view of `t` (ADR-text-positions-v3 D10: a position belongs to the text the body uses it with); cause unknown, suspected views.nika result-source of a local bound by `??` from an optional parameter
Needs: none
Changelog: A function taking a text and a `text::Match` can return a cut of the text at the match's `start` or `end` (#3166).
Issue: broke I7: the suspected cause (emit_types knows only the package's own view-holding structs) named no check to settle it; it held, behind a first cause in views.nika (the field of a std type was taken as a view of the by-value Match)
Disk freed: none; cache 2.7G, disk 7.1G free, no new entry over 100 MB
Friction: scripts/probe.nika --file refuses a scratchpad path ("not a relative path below the working directory"), so probes ran with nikaia run in the scratchpad
Reviewed: 4117499e285b5f33c3b2fea0473045b5041aebae635184879516ab229b023197
Pushed: local d2274e220f4c38222ab0b595cf7412a54380cdca
Attribution: Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
