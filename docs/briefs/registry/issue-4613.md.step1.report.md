Result: done
Files: crates/nikaia-std/src/html.rs tests/compiler/tests/a_template_hole_takes_text_a_value_owns.nika tests/compiler/tests/a_template_hole_takes_text_a_value_owns.stdout
Commit: std: a template's hole takes text a value owns
Body: `html::Render` had no impl for a block's text (ADR-327 D4), which Nikaia's `String` is, so a hole holding a field, a list's element or an owned local was accepted by the checker and refused by rustc (NK1343). The trait is existing Rust with no Nikaia form, so the impl stands beside the others.
Part: #4613
Changelog: A `dsl html` hole takes owned text (a field, a list's element, a local), which was an internal compiler error.
Reviewed: 64139cfea7c05a893f57de0d9f52effabe80c9f2211766cc86bf5eabbf8946be
Pushed: local 75bd85f238bfbcea26dd748ec8527fa24a76e1fd
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
