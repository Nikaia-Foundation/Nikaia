Result: done
Files: crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_function.rs tests/compiler/tests/grammar_an_action_ends_in_a_view.nika tests/compiler/tests/grammar_an_action_ends_in_a_view.stdout tests/compiler/tests/grammar_an_action_ends_in_a_view.stderr
Commit: grammar: an action may end in `s.bytes` or, in a `String?` rule, a view
Body: Two commits. `grammar: return in an action ends it with the rule's value` (9d95fc95, Part of #1040): an action that returns early is lowered as a body of its own (`emit_returning_action`), as a failing action was; a `return` in a rule of both kinds of text is wrapped (`EmitScope::either_rule`); Part II 10.1 has its sentence. Off the path, in the same commit: an action that can fail in a rule of both kinds of text, and `{ null }` in such a `String?` rule, reached rustc; a rule without a result drops what its action ends in; `return e` where a function or a rule declares no result is NK1104 instead of a rustc error, which adds NK1104 to one already refused block of tests/specification/EXPECTED.txt (Part I #11). This commit: the last value of an action takes `s.bytes` into `Bytes` and a view into `String?`, as `return` does. No Rust written by hand.
Fixes: #1040
Tests: grammar_an_action_returns_early, grammar_an_action_returns_the_wrong_type_is_refused and grammar_an_action_ends_in_a_view fail on $NIKAIA_OLD and pass now; tests/compiler --filter grammar 156 ok; it grammar + specification:: 99 ok; clippy clean; pre-push green (expectations 1029 tests); lower-std run again on the rebuilt compiler
Gate: green
Deviation: none
Found: a lambda with a text parameter chosen by an `if` or a `match` as an argument reaches rustc (NK1343, `implementation of FnMut is not general enough`); it should build and print `a!`, as the same program with `i64` in place of `String` builds. Probe, `nikaia run scripts/probe.nika -- --file F.nika`: `use std::cli` / `fn shown(a: String, say: fn(String) -> String sync) -> String { return say(a) }` / `fn main() throws {` / `let polite = cli::args().len() > 5` / `println(shown("a", if polite { fn(x) { f"{x}, " } } else { fn(x) { f"{x}!" } }))` / `}`; the `match` form `shown("a", match n { 5 => fn(x) { f"{x}, " }, else => fn(x) { f"{x}!" } })` with `let n = cli::args().len()` fails the same. Cause suspected: the closures in the arms are written without the parameter type, so rustc infers one lifetime for `&str` (check: `nikaia lower F.nika` and annotate `|x: &str|` by hand)
Found: a lambda chosen by an `if` for a parameter whose code type may pause (no `sync`) reaches rustc (NK1343, `i64 is not a future`); it should build and print `3`, as `shown(1, fn(x) { x + 1 })` builds. Probe, `nikaia run scripts/probe.nika -- --file F.nika`: `use std::cli` / `fn shown(a: i64, say: fn(i64) -> i64) -> i64 { return say(a) }` / `fn main() throws {` / `let polite = cli::args().len() > 5` / `println(shown(1, if polite { fn(x) { x + 1 } } else { fn(x) { x + 2 } }))` / `}`; with `-> i64 sync` it builds. Cause unknown
Needs: none
Changelog: `return e` in a grammar's action ends the action with the rule's value, and the parse goes on (Part II 10.1). A value returned where a function or a rule declares no result is refused by the checker (NK1104). An action may end in the bytes of a text where its rule returns `Bytes`, and in a view of the input where its rule returns `String?`.
Issue: complete
Friction: each change to a checker or emitter file cost a cycle of 10 to 15 minutes, most of it the second `lower-std` on the rebuilt compiler
Disk freed: none; target/nikaia-project-tests 3.1G, 40G free; one new cache entry over 100 MB: build-time/4f5e82b2... (413 MB)

Reviewed: 5c774d09e716eb6abf48e176c3c21995f2f352b277e0ee02fcf2f7bdf2760afd
Pushed: local 91fa6e8b2e073e48a47d636237aad75b82208427
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
