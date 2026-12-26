Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/channel_send_text_literal.nika tests/compiler/tests/channel_send_text_literal.stdout
Commit: A text literal sent on a channel declared with its item type is built as that item's text
Body: Reproduced on develop 2cfb67ca2: `channel::bounded[String](8)` then `tx.send("x")` lowered as `tx.send("x")` and rustc refused it (NK1343, wants Text). Cause traced: `channel::Sender::send` declares `value: ?` (open on purpose, so an untyped channel takes its type from its first send, ADR-149 D1), so `check_core_call_on` checked the argument against nothing and `text_literal` never marked it in `owned_texts`. Fix: `check_core_call_on_now_expected` fills a `send`'s open `value` with the item type of a local `Sender` declared with one (new `check_core_call_on_sender_item`), the way it already fills a map's `insert`. The literal and an `if` of literals now lower as `String::from("x")` and print `x`.
Fixes: #3198
Pushed: local 6fbb01d2067ab8b25cc28054c202fdd489963389
Tests: new tests/compiler/tests/channel_send_text_literal (literal and an `if` of literals) FAILED on $NIKAIA_OLD (NK1343 x3), ok with --both-settings on the new binary; the 30 tests/compiler tests that call `.send(` all ok with --both-settings; lower-std fixpoint clean (second build was a no-op); cargo fmt, clippy --all-targets
Gate: green
Deviation: none
Found: A text-literal local sent on a channel declared `String` is accepted and refused by rustc: `use std::channel` / `fn main() throws { let (tx, rx) = channel::bounded[String](8)` / `let s = "v"` / `tx.send(s)` / `println(rx.recv() ?? "none") }` gives `error[NK1343]: Internal compiler error ... Rustc output: mismatched types` at `tx.send(s)` (target/fast/nikaia run, built from HEAD plus the fix for #3198; the lowered Rust is `let s = "v"; tx.send(s).await;`); it should print `v`, since the checker accepted it. The twin `let mut v: Vec[String] = Vec()` / `v.push(s)` works and lowers `let s: String = String::from("v")`. Suspected cause: in text_tiers.nika the `put_into_container` path runs only when `puts_its_argument(method)` (tiers.nika `PUTS`) holds and `place_of(receiver)` is a container, and neither covers `send` on a `channel::Sender`, so the local stays a view. Settling check: `nikaia check --tethers` on the probe, or add `send`/`Sender` to those predicates and see whether `s` is declared `String`.
Needs: none
Changelog: A text literal (or an `if` of text literals) sent on a channel made with `channel::bounded[String](n)` now builds; before, the checker accepted it and rustc refused the lowered code (NK1343).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.2G, / 6.5G free, no new cache entry over 100 MB)
Reviewed: 91960c9dbe9554f87dd0f3e6f1471ebf5e3ce8811076555d0a7c2c2166023c6c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
