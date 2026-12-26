Result: done
Partial: crates/nikaia-std/src/compiler/lowered.rs
Files: crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs tests/compiler/tests/a_split_fallback_of_a_literal_view_keys_a_map.nika tests/compiler/tests/a_split_fallback_of_a_literal_view_keys_a_map.stdout
Commit: A split's view in a tuple fallback stays the view it is: `(rest, "")` lends `&*rest`, not `&rest`
Changelog: none
Part: #1625
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 901c3b797b4dfad4aea3782259769176bd43e9a4a472d9e61e1da0c65621923c
Pushed: local d7c89cf5dda089af93dce6bee87c0f850bb425a3
