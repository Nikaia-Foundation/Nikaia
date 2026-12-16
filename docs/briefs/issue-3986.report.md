Result: done
Gate: green
Tests: new tests/compiler/tests/a_kind_arm_handing_back_narrowed_text_is_a_view_of_the_parameter.nika (.stdout `ab -` / `cd other`; the issue's probe as `-> String?` with a `null` arm, and `-> String` with a literal arm), --both-settings ok; both drew NK1104 on the pre-fix binary (4ae084046), probed before the change, no stashed run (shared checkout); the probe prints `ab -` with no warning, and `-> ref String?` still warns NK1261 as redundant, which now holds; --filter kind/option/text/view 797 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (rebuild after the second lower-std a no-op); cargo fmt, clippy -D warnings clean
Deviation: the rule counts a kind match whole (every non-`Text` arm `null`, a text literal or a jump), not arm by arm as the `if` over a `String` parameter is split, so no arm of text of its own meets the narrowed view as mixed text in a kind arm the emitter has no wrap for
Found: `fn text[K](key: ref K) -> String sync { return match K::kind { Text => key, else => panic("no") } }` with `fn main() throws { println(text("ab")) }` gives NK1104 "You're returning a view of a `String`, but the function is declared to return a `String` of its own" at `key`; it should print `ab`, as `fn t(key: ref String, c: bool) -> String sync { return if c { key } else { panic("no") } }` does (ADR-text-representation-v2 D2); traced: text_tiers.nika kind_text_arms_lent takes only `null`, a literal or a `return`/`break`/`continue` beside the `Text` arm, and the tiers pass has no syntactic test for a call that never returns
Needs: none
Changelog: A `match K::kind` arm handing back a `ref K` parameter as text (`Text => key`) makes a `String` or `String?` result a view of the parameter, as `key` of `key: ref String` does (was NK1104, and `-> ref String?` drew NK1261)
Issue: fits I1-I13; I7 confirmed: text_tiers.nika's result inference (lendable_parameter) lends only a parameter declared plain `String`, so a narrowed `ref K` read flowed into the result as nothing and the result stayed owned
Friction: none
Body: text_tiers.nika (flow_result): a tail `match` on a type parameter's kind (`K::kind`) whose `Text` arms hand back a parameter written `ref K` and whose other arms hand back `null`, a text literal or jump (kind_text_arms_lent, a_lent_parameter_of, reading the arm with check_reflect_arm) flows view kinds into a `String`/`String?` result, so the result is decided a view of the parameter and lowers as `Option<&str>` / `&str`, as `-> ref String?` did. nikaia.proofs is lower-std's ledger output. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_kind_arm_handing_back_narrowed_text_is_a_view_of_the_parameter.nika tests/compiler/tests/a_kind_arm_handing_back_narrowed_text_is_a_view_of_the_parameter.stdout
Commit: A kind arm handing back the narrowed text of a ref parameter is a view of it
Fixes: #3986
Reviewed: 20cfe1a504ac910d525c5ab9b46c871f027272aa1c459b9a633d56a5166865ac
Pushed: local 0fc3431934208ded47d5a120b079c2e0ce290794
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
