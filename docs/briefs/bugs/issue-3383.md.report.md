Result: done
Files: crates/nikaia-std/src/compiler/check_walked.nika crates/nikaia-std/src/compiler/views.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_walked.rs crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia/src/check/host.rs crates/nikaia/src/views.rs crates/nikaia/tests/it/stored_views.rs tests/compiler/tests/a_match_parameter_unwrapped_by_a_default_cuts_its_text.nika tests/compiler/tests/a_match_parameter_unwrapped_by_a_default_cuts_its_text.stdout
Commit: views: a text::Match local bound by `??` is a position of the text it cuts, not a view of its parameter
Body: On develop the issue's `text::Pos?` probe already passes, but the `text::Match?` shape with an owned text (`fn make() -> String`) still fails: `fn opt2(t: String, m: text::Match?) -> String { let k = m ?? return t; return t.after(k.end) }` called as `opt2(s, s.find("="))` gives NK2302 "`opt2` hands back a view of `m`, which it takes by value" (also with `let e = k.end; return t.after(e)`); a literal text, a non-optional `m: text::Match` and an annotated `let k: text::Match` pass. Expected: accepted, the cut is a view of `t` (ADR-text-positions-v3 D1, D10). Cause, traced: views.nika `rsrc_library_position` typed the field's base only by `type_of`, which knows parameters, not locals; a local's checked type reaches `flow.annotated` only through text_tiers `tier_written_type`, which spells no qualified name (`text::Match`), and the NK2302 pass (`rsrc_findings`, from `views_checked_in`) was handed no let types at all. Fix: `view_findings` (CheckWalkedPasses, check_walked.nika) takes `state.facts.let_types`, passed through the Rust adapter (`views::check`/`check_in`, host.rs; a signature change of existing adapter Rust, no new logic) into `rsrc_findings`'s unit; `rsrc_block` keeps a local's unannotated library type in a new `ResultSrcFlow::library` map, and `rsrc_library_position` reads it, then the local's annotated or built type, then the parameter's. `nikaia fmt` also wrapped three long lines of views.nika already in HEAD. stored_views.rs passes an empty let map to keep compiling.
Fixes: #3383
Pushed: local 7dd2453c872afb54dc22994cdcd05c547ba592c7
Tests: new a_match_parameter_unwrapped_by_a_default_cuts_its_text failed on the unfixed binary (NK2302 at after_match and after_end), ok --both-settings after; filters text_match_parameter_cut, a_view_cut_from_a_by_value_parameters_own_field_is_refused, a_view_of_a_by_value_parameter_stored_through_a_let_is_refused, a_position_parameter (4), a_found_position, text_pos_ (13), views_ (88), hands_back (29), by_value (10) all ok --both-settings; it stored_views 29 ok; clippy clean; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `text::Match` unwrapped by `??` from an optional parameter (`let k = m ?? return t`) cuts its text without NK2302: `t.after(k.end)` is a view of `t`, not of `m`.
Issue: wrong I7: the suspected views.nika result-source of the `??` local was the place, but the cause was that the local had no type there (`tier_written_type` spells no `text::Match`, and the NK2302 pass got no let types); the issue's `text::Pos?` probe already passed on develop, only the `text::Match?` shape with owned text failed, now as NK2302, not NK1104
Friction: none
Disk freed: none (cache 1.9G kept, 5.6G free on /; no new entry over 100 MB; scratch target/i3383 removed)
Reviewed: db7299afecfe2e2050eb0f0fcae5f15d1e5f0721bb1bbcaab2d435385f10bee3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
