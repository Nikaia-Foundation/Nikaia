Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs tests/compiler/tests/a_for_over_a_receiver_walks_what_the_channel_sends.nika tests/compiler/tests/a_for_over_a_receiver_walks_what_the_channel_sends.stdout
Commit: A `for` over a channel receiver waits for each value
Body: `for x in rx` over std's channel::Receiver (ADR-wait-order-v1 D1, D3; Part II 12.5 "a `for` over a receiver") had no element type (Unknown, element_walked knows no Receiver) and no pausing step, so the emitter wrote `rx.iter()` and rustc refused it (NK1343). Cause traced: check_core_stmt_for walked the Receiver as a plain named type, not emit_stmt_for alone. Fix: check_core_stmt_received_walk types such a walk as a pausing Seq of the channel's value type (a program's own `Receiver` excluded via check_core_stmt_an_end) and records CheckFacts.receiver_loops; the pausing-loop path of emit_stmt_for_walked lends the receiver (`let __nikaia_sequence = &rx`) and steps it with `while let Some(x) = __nikaia_sequence.recv().await`. Probe of the issue now prints 3 (was NK1343 "no method named `iter` found for struct `nikaia_std::channel::Receiver<T>`").
Fixes: #3538
Pushed: local f5836780b40d3aaa0c02775dc3c06b71fe619568
Tests: new a_for_over_a_receiver_walks_what_the_channel_sends (String items in a task, i64 items through a named fn with `break`) FAILED on $NIKAIA_OLD (NK1343), ok on new binary with --both-settings; tests/compiler --filter channel 25/25, receiv 22/22, wait 31/31; lower-std fixpoint; clippy -p nikaia-compiler clean; pre-push green (expectations 930)
Gate: green
Deviation: none
Found: every `async(detached) fn` binding warns "Unreachable expression" though the program runs right: `fn main() throws { let w = async(detached) fn { return 1 }; println(f"{w.join()}") }` gives `warning: Unreachable expression.` at the `let w` line and then prints 1; it should print 1 with no warning (the task's value is used by join); cause unknown, suspected a rustc unreachable_code warning on the lowered task's closure passed through as a Nikaia warning (async lane)
Needs: none
Changelog: `for x in rx` walks a channel: each step waits for the next value and the loop ends once every sender is gone (ADR-wait-order-v1 D1, D3).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 447M, / 49G free; no new cache entry over 100 MB)
Reviewed: c61fd5ae7142441b6965114f5e5488af35649f5482d9a9d365bb0b0c53b7b26c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
