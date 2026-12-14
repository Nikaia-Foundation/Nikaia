Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs
Commit: A field of a lent struct parameter, or of a for binding over a lent list, stored into a mut parameter or handed back is a view, on develop's walked inference (ADR-views-v4 D5, D16, D32)
Body: Ports the parameter forms of aba7482c and a2b3adcf (lost in the 8abb231c merge) onto develop's text_tiers.nika: the hand-back pass counts field reads of a struct literal handed back or pushed/inserted into a mut parameter (hb_stored_fields, hb_private_fields, TextDeclared.private_fields), maps a for binding over a list parameter to it (hb_walked_lists, hb_walked_binding, hb_binding_only_read) and counts ns[0].raw (hb_a_field_of_an_element), so the parameter is written ref; tier_struct_field makes a lent_field value a view; the tiers mark a for binding over a lent list with TierLocal.lent_walk (beside develop's walked bool, no second walk) so lent_root takes it and ns[i], and lent_field a text binding whole. check_boundary's a_lent_list_parameter survived the merge. Second lower-std changed no lowered file (fixpoint).
Fixes: #2879
Tests: the three named tests pass --both-settings (failed on target/bins/9be0d45b4876 with NK1102/NK2105, NK1102, NK2106); --filter view 297/297, --filter keep 144/144 (a first run had 12 'settings disagree' under load, each passed alone and the rerun was green), --filter walked 16/16 both settings; packages/yaml 38/38; clippy -p nikaia-std clean; pre-push adr-refs red on emit_grammar.nika and two grammar_* tests, not touched here
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text field of a lent struct parameter, of a `for` binding over a lent list or of `ns[0]`, put into a struct literal that is handed back or pushed into a `mut` parameter, is a view of the parameter again: `fn walk(n: Node, mut out: Vec[Event]) { out.push(Event { value: n.raw }) }` lowers to `fn walk<'a>(n: &'a Node, out: &mut Vec<Event<'a>>)` with no copy (ADR-views-v4 D5, D16, D32)
Issue: complete
Friction: pre-push adr-refs red on develop from emit_grammar.nika:816,1231 and grammar_entry_input_made_in_the_call_is_kept.nika / grammar_members_text_without_escapes_views_the_input.nika citing archived ADRs; --filter keep --both-settings gave 12 transient 'settings disagree' failures under machine load
Disk freed: none (target/nikaia-project-tests 3.1G, 7.9G free on /; new entry over 100 MB: yaml-facade/debug 1728 MB)
Reviewed: 248c2f10ff0db898240b36b81bd9bfde75c1d599988fce0c8adb1bcc177522bd
Pushed: local aa2fa6d652c6a99e659e13e3b2613f5a13f59592
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
