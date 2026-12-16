Result: done
Gate: green
Tests: probe of #3568 prints `a\tb` (before: NK1343 `mismatched types`); known defect a_text_escape_control_result_is_returned moved into tests/ by `nikaia test --known` and passes --both-settings; new a_text_escape_control_result_is_kept_and_handed_on (a returned `let`, an argument, a pushed element) drew NK1343 `mismatched types` with the import taken out and passes --both-settings with it; tests/compiler --filter text, --filter view and test --std --filter grammar_ green (346, 407 and 21 passed, run after both fixes); cargo fmt, clippy -D warnings clean; pre-push green
Deviation: the fix is in hand-written Rust wiring (crates/nikaia-std/src/lib.rs mounts text.rs, error.rs reads its result), the To build item's second option; no emitter change. For #557 / #125: lib.rs +1 `use`, error.rs 3 call sites `.as_str().to_owned()`
Found: `text::escape_control` of a lent `String` parameter is refused NK1102 while its contract says `views = ["s: borrowed"]` and NK1350 calls a `.clone()` for the same call needless: `use std::text` / `fn shown(s: String) -> String { return text::escape_control(s) }` / `fn main() throws { let mut g = String(); g.push_str("a\tb"); println(shown(g)) }` (one statement per line) gives `error[NK1102]: text::escape_control expects s to be a String of its own, but you're passing a view of a String` with the note `text::escape_control keeps its s after the call returns`; it should print `a\tb` (the contract in crates/nikaia-std/std.contracts, `[fn."text::escape_control"]`, says the parameter is only borrowed), suspected: NK1102's check reads the declared signature `(s: String)` and not the contract's `views`, settled by tracing where NK1102 is raised (scripts/where.nika -- NK1102)
Needs: 
Changelog: `text::escape_control` answers a program's `String`, so its result can be returned, bound with `let`, passed on or pushed into a list
Issue: meets I1-I13; the suspected cause held: std's `text` module was the one lowered std module mounted without the block names, so text.rs's `String` was Rust's while a program's is `nikaia_std::block::Text`
Friction: none
Body: crates/nikaia-std/src/lib.rs brings `crate::block::names::String` into `text`'s lowered module, as `bigint` and the runtime modules do, so `escape_control` returns `Text`; the three Rust callers in error.rs that want Rust's `String` take `.as_str().to_owned()`; every other Rust caller formats it or hands it to `Display`
Files: crates/nikaia-std/src/lib.rs crates/nikaia-std/src/error.rs tests/compiler/tests/known/a_text_escape_control_result_is_returned.nika tests/compiler/tests/known/a_text_escape_control_result_is_returned.stdout tests/compiler/tests/a_text_escape_control_result_is_returned.nika tests/compiler/tests/a_text_escape_control_result_is_returned.stdout tests/compiler/tests/a_text_escape_control_result_is_kept_and_handed_on.nika tests/compiler/tests/a_text_escape_control_result_is_kept_and_handed_on.stdout
Commit: The result of text::escape_control is a program's String
Fixes: #3568
Reviewed: 540039d2448139bc207ca5cdd9c2ae07b40fe3d91177818c4eb613889b74b19b
Pushed: local 8d63d66b7dc665911d1e1298d69dad3287b3f07d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
