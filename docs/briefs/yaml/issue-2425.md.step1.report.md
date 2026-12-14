Result: partial
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/views.nika docs/specification/10-nikaia-light.md tests/compiler/tests/a_view_of_a_lent_parameter_stored_into_a_mut_parameter_keeps_nothing.nika tests/compiler/tests/a_view_of_a_lent_parameter_stored_into_a_mut_parameter_keeps_nothing.stdout tests/compiler/tests/a_caller_may_not_change_what_a_mut_parameter_views.nika tests/compiler/tests/a_caller_may_not_change_what_a_mut_parameter_views.stderr
Commit: A mut parameter may receive views of another lent text parameter, inferred (ADR-views-v4 D32)
Part: #2425
Changelog: A `String` parameter put into a struct literal that is pushed, inserted or set into a `mut` parameter is lent, not kept: `fn walk(s: String, mut out: Vec[E]) { out.push(E { v: s }) }` lowers to `fn walk<'a>(s: &'a str, out: &mut Vec<E<'a>>)` with no copy, and a caller that changes `s` while `out` lives is refused with NK2305 (ADR-views-v4 D32).
Reviewed: 617de677134d8322a4376d6d6c154445b59c21edf2fd4004f69397b1cea0a66b
Pushed: local 4cd478955094bab9bc24a97a5f5dd871fc596c5b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
