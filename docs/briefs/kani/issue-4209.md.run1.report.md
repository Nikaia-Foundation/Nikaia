Result: blocked
Pushed: none
Tests: Kani 0.68.0 (the pinned KANI_VERSION, the only Kani installed) on the issue's probe, pasted into the kani-crate that `nikaia test --kani` wrote for a scratch program: the `forget` harness under proof_for_contract gives SUCCESSFUL (0 of 362 failed) in 0.49 s; the same harness without `forget` (proof_for_contract) and under plain kani::proof both stop in kani-compiler with the ICE at intrinsics.rs:243:17 `assertion failed: matches!(output.kind(), TyKind :: RigidTy(RigidTy::Int(IntTy::I32)))`, the catch_unwind ICE.
Gate: green
Deviation: none
Found: On the pinned Kani 0.68.0, every harness that drops a block Vec ICEs in kani-compiler at intrinsics.rs:243 (catch_unwind), whether contracted or not: `#[cfg_attr(kani, kani::requires(xs.len() <= 8))] fn f(xs: &Vec<u8>) {}` with `#[kani::proof] fn h_plain() { let a0 = Vec::<u8>::from(kani::vec::any_vec::<u8, 8>()); f(&a0); }` (Vec = nikaia_std::block::names::Vec) gives `Kani unexpectedly panicked at kani-compiler/src/intrinsics.rs:243:17`, and the same body with `::core::mem::forget(a0);` gives SUCCESSFUL. So today the emitted `forget` also keeps contract harnesses off this ICE. This is the subject of #4167 (Kani mode: no harness reaches catch_unwind). Where the drop path reaches catch_unwind is not traced (task-block lib.rs:2453 and :2557 and boxed.rs:412 are the crate's catch_unwind sites; suspected).
Needs: #4167
Changelog: none
Issue: broke I3: it does not name #4167 as a dependency. Its Done-when ("SUCCESSFUL within the kani job's time limit", and so on the pinned Kani 0.68.0) and step 3 cannot hold before #4167: without `forget`, 0.68.0 ICEs on the drop, which is the catch_unwind ICE #4167 removes. Step 1 (stub Where::deallocate, then trace the loop) also needs a Kani that compiles the drop: Kani main 9bf41c8, which the #4121 run built and then deleted, or #4167 landed. It should say `Needs #4167`.
Owner: none
Comment: #4167 Blocks #4209: on Kani 0.68.0, any harness that drops a nikaia_std block Vec ICEs at kani-compiler intrinsics.rs:243 (catch_unwind), plain kani::proof as well as proof_for_contract. The emitted `forget` in contract harnesses is the only thing that keeps them off it today, so #4209 cannot take the `forget` out until this lands.
Friction: The pinned Kani 0.68.0 cannot compile a block Vec drop, and the Kani main build the #4121 run used (about 3.8 GB) was deleted, so neither the drop nor a stub of Where::deallocate can be checked here before #4167.
Disk freed: 262 MB (scratch Kani target); target/nikaia-project-tests 767M; / 34G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #4167, #4223
Supervisor: 2026-12-20, the drop ICE was the thread-local destructor, fixed by #4210 (391760332); #4223 is closed; #4209 does not wait for #4167.
Needs: none
