Result: done
Files: crates/nikaia-std/src/compiler/emit_item.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_item.rs tests/compiler/tests/trait_method_awaits_code.nika tests/compiler/tests/trait_method_awaits_code.stdout
Commit: A trait method that awaits code it is handed has no + Send at user-parallelism yes
Body: Probe of the issue (trait Walk { fn each(ref self, f: fn(i64)) } ... s.each(fn(v) { let w = v + 1 })) with `nikaia run --user-parallelism yes` on HEAD 4e9334cf9 gave NK1343 "future cannot be sent between threads safely" (CallRefFuture of `impl AsyncFnMut` not Send, required by the trait's `-> impl Future + Send`); at `no` it printed 4, and Part I 1.2 / ADR-269 D12 say both settings mean the same. Traced: emit_item.nika, trait method head (`+ Send` follows the executor, ADR-288 D26); stable Rust cannot bound an `impl AsyncFn` parameter's CallRefFuture, so no impl can keep that promise. Fix: a trait method whose code parameter lowers to `impl AsyncFn..` is declared without `+ Send`; a call on a known type still leaks the impl's own Send (checked in plain Rust: need_send(concrete call) and a generic call monomorphised on S both compile). Now prints 4 at both settings.
Fixes: #2054
Tests: new tests/compiler/tests/trait_method_awaits_code (both settings) green on the fix, FAILED on $NIKAIA_OLD (NK1343, the settings disagree); `nikaia test --both-settings --filter trait` 30 passed; lower-std fixpoint (second build no-op); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Trait methods that run pausing code they are handed now build at user-parallelism yes: their declared future no longer promises Send, which stable Rust cannot prove for such code (#2054).
Issue: complete
Friction: none
Disk freed: none (cache 560M, 18G free, no new entry over 100 MB)
Reviewed: 27e963ffa1d1351201a99f24a9eaa8565abaaa0620fe443af707756419384a62
Pushed: local 4ee7b48a46381166b6ae1c731aeaa555ffb740e0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
