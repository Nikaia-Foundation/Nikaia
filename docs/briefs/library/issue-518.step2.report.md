Result: done
Files: crates/nikaia-compiler/src/build_eval.nika crates/nikaia-compiler/src/check_host.nika crates/nikaia-compiler/src/lowered/build_eval.rs crates/nikaia-compiler/src/lowered/check_host.rs tests/compiler/tests/comptime_runs_a_grammar_of_another_package.nika tests/compiler/tests/comptime_runs_a_grammar_of_another_package.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: A comptime runs an entry of another package's grammar
Part: #518
Changelog: `comptime X = lib::Num::n("4")` runs a package's `pub grammar` while the program is built, as one of the program's own; it was NK1127, "this compiler's fault".
Reviewed: 76a105c0c0006241f7159289669f50cafb990c3c381d820459277600e8f9d419
Pushed: local cd75cab44464c4f1370a7d2e605d8a0c3d28aee2
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
