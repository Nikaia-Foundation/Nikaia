Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs tests/compiler/tests/text_cut_pushed_reuses_buffer.nika tests/compiler/tests/text_cut_pushed_reuses_buffer.stdout
Commit: A trim or a cut at a text::Pos pushed into the caller's list takes its local's buffer (ADR-text-reuse-1 D2)
Body: late_pushed_cut takes given_cut_source (trim*, before, after, between of a name, besides index cuts) and no longer counts the pushed cut's own temporary as a view beside the push; tier_expr, the checker (check_core_expr_pushed_cut), buffers (origins_of) and the emitter (given_cut wrapper) handle the MethodCall cut as the index cut.
Part: #1589
Tests: text_cut_pushed_reuses_buffer new, green --both-settings, FAILED on target/bins/6a66336b14dd/nikaia; a_cut_pushed_into_the_callers_list_owns_its_buffer, a_given_cut_is_shrunk_where_it_leaves, a_changed_trim_takes_its_source_text, a_changed_cut_takes_its_source_text, text_replace_in_place green --both-settings; it text_tiers:: 58 passed; clippy clean; pre-push green; lower-std fixpoint
Gate: green
Changelog: A trim or a cut at a position (`line.after(m.end)`, `line.trim()`) pushed into a caller's list takes the dying local's buffer, as an index cut does: the function takes no keep tether (ADR-text-reuse-1 D2).
Reviewed: 794a2159386c639ef47e55afe91ed615b193d2c8326ed9efd441f3f0ad46d5a9
Pushed: local fedf8b2f1e85e5fc88e7279850f334e66b987218
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
