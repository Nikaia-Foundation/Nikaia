Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/channel_send_of_a_text_literal_local.nika tests/compiler/tests/channel_send_of_a_text_literal_local.stdout
Commit: A text literal local sent on a channel of String is built into text of its own
Body: Probe `use std::channel` / `fn main() throws { let (tx, rx) = channel::bounded[String](8)` / `let s = "v"` / `tx.send(s)` / `println(rx.recv() ?? "none") }` gave NK1343 (rustc mismatched types, lowered `let s = "v"; tx.send(s).await`) on develop 2ab6a36db; it now prints `v` (the checker accepts it, so Part I's String send must run). Cause traced: text_tiers.nika method_kinds put a literal local handed to a method into owned text only for PUTS names on a declared container, and `send`/`try_send` on a `channel::Sender` is neither; the local's kinds are `lasting` (not `still`), so the fix is a new rule: each argument every `std` entry of that method name keeps by value (ledger `keeps`, new `std_kept_arguments`) marks a literal `let` it reads as owned (`owned_literal_lets`, as #1269's std-list rule does) and a still view as kept (`kept_unseen`). Lowered now `let s: String = String::from("v")`.
Fixes: #3401
Tests: new tests/compiler/tests/channel_send_of_a_text_literal_local (send and try_send) failed on $NIKAIA_OLD (NK1343 at both sends), passes --both-settings; tests/compiler --filter channel 20 ok, literal 113 ok, send 18 ok, keep 216 ok; it text_tiers:: 56 ok; lower-std fixpoint stable; clippy --all-targets clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text-literal local sent on a channel of `String` (`send`, `try_send`) now builds and runs instead of failing in rustc (NK1343).
Issue: wrong I7: the suspected PUTS/place_of predicates were not the whole cause; the literal local is `lasting`, not `still`, so even with `send` added kept_args would not have fired, and the fix needed `owned_lets` driven by the std ledger's `keeps`
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.9G, 8.1G free, no new entry over 100 MB)
Reviewed: f54915d9628c1fa4e96474c1e06c98c594f434d8cd9fd83e2ae15dac42cfc09e
Pushed: local e1b978284b63f8c27e79a51986d29ae2b2edb267
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
