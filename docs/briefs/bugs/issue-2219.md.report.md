Result: done
Files: crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs tests/compiler/tests/catch_boxed_message.nika tests/compiler/tests/catch_boxed_message.stdout
Commit: emit: error.message() in a handler the box reached asks its Display
Body: Probe `let t = f().clone() catch { error.message() }` (f throws `Bad::Neg`, `impl Error for Bad { fn message(ref self) -> String { "neg" } }`) gave NK1343 (no method `message` on `Box<dyn std::error::Error>`) on develop f909e6c8; it should print `neg` (Part I 7.1, ADR-280 D30: every error has `message()`). Cause traced: every handler that gets the boxed error (a failing call nested in the guarded expression, #721; a call through a function field, ADR-351 D2) wrote `error.message()` as is, and the box has no `message` (`error.full()` has the `Full` trait, `message` had nothing). Fix in `emit_core_method_arm` (emit_core_calls.nika): with `scope.caught_sum == ""` (the box), `error.message()` becomes `error.to_string()` (`.into()` on block types), since every error's Display is its message (emit_item writes Display from `message`; `Raised`/`Thrown` display the inner error). Now prints `neg`; the `fs::read_to_string(..).clone() catch { error.message() }` shape runs too.
Fixes: #2219
Tests: new tests/compiler/tests/catch_boxed_message (nested `.clone()` and field-call shapes) failed on $NIKAIA_OLD (NK1343, no method `message` on the box), passes --both-settings on the new binary; `nikaia test --filter catch` 17 passed; lower-std fixpoint stable (lowered diff hash same after a third run); clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: `error.message()` in a `catch` handler that receives the boxed error (a failing call nested in the guarded expression such as `f().clone()`, or a call through a function field) no longer stops with an internal compiler error.
Issue: wrong I7: the cause is not the `.clone()` wrapping as such; any handler bound to the boxed error (a function-field call too) lacked `message()`
Friction: scripts/probe.nika refuses a --file in the scratchpad (wants a path below the checkout), so probes ran with `nikaia run` directly
Disk freed: none (cache 725M, 11G free, no new entry over 100 MB)
Reviewed: 2da42d8c47ee825c4a328a5da518f49be96b1a43816b7284dc23f84ab0dd947e
Pushed: local 2b881f94a99bd13e6ccf2c7008a97a2a31badeb6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
