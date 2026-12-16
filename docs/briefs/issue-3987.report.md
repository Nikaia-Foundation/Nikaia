Result: done
Gate: green
Tests: new tests/compiler/tests/a_kind_arm_handing_back_narrowed_text_beside_a_panic_is_a_view.nika (.stdout `ab`/`cd`/`ef`; a `Text => key` arm beside `else => panic("no")`, beside a call of an own `fn stop() -> never`, beside `process::exit(2)`), --both-settings ok; on the pre-fix binary (0fc343193) the same program drew NK1104 at each of the three `Text => key` arms (scratch run before the change); --filter kind 44 ok, text 351 ok, view 412 ok, never 27 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (rebuild after the second lower-std was a no-op); cargo fmt, clippy -D warnings clean
Deviation: none
Found: none
Needs: none
Changelog: A `match K::kind` arm handing back a `ref K` parameter as text beside an arm that never gives a value (`panic(...)`, a call of a function returning `never` such as `process::exit`, a `throw`) makes a `String` result a view of the parameter, as beside a jump (was NK1104)
Issue: fits I1-I13; I7 confirmed: kind_text_arms_lent skipped only tier_a_jump, null and text literals, so a `panic` arm returned false
Friction: none
Body: text_tiers.nika: kind_text_arms_lent (the rule of the fix for #3986) skips an arm tail a_never_call answers true for: a `throw`, a call of `panic` (unless the program declares its own), of a program function declared `-> never` (walk.declared.fns), or of a std function whose ledger signature returns never (ask.library, `process::exit`). No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs tests/compiler/tests/a_kind_arm_handing_back_narrowed_text_beside_a_panic_is_a_view.nika tests/compiler/tests/a_kind_arm_handing_back_narrowed_text_beside_a_panic_is_a_view.stdout
Commit: A kind arm handing back the narrowed text beside a panic is a view of the parameter
Fixes: #3987
Reviewed: 96e12175f550827ff0595e66456eecaabbe2f3b6ffc43ca265e60e464a7e074d
Pushed: local 9459fd9bdb0233d6ee91a30916686f07c70ad4e5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
