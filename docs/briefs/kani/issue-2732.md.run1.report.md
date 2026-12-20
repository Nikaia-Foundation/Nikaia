Result: blocked
Files: none
Commit: none
Body: Step 1 of the supervisor's order worked; nothing in Nikaia to change. Probe on develop 157f85e44 (the map is now Nikaia's own table, no longer hashbrown): the issue's loop `for (_, mut v) in m { v = v + 1 }` over `collections::HashMap[i64, i64]` lowers to `for v in m.values_mut() { *v = *v + 1; }` on `collections::TrustedMap<i64, i64>`; that emitted crate plus a hand `#[kani::proof] fn __probe_bumped() { assert_eq!(bumped(10), 11) }` under cargo kani 0.68.0 still panics at kani-compiler/src/intrinsics.rs:243:17 `assertion failed: matches!(output.kind(), TyKind::RigidTy(RigidTy::Int(IntTy::I32)))`. Backtrace: Intrinsic::from_instance <- BodyTransformation::body_ref <- reachability. Line 243 is the `"catch_unwind"` arm (tag kani-0.68.0). The map is not the cause: a crate holding only `#[kani::proof] fn h() { let r = std::panic::catch_unwind(|| 1 + 1); assert!(r.is_ok()); }` gives the same panic on 0.68.0, so any harness that reaches `catch_unwind` panics (nikaia-std has 14 calls: rt/mod.rs, tasks.rs, par.rs, lock.rs, task-block, tether). Cause traced: rustc changed `catch_unwind`'s return type from i32 to bool (rust-lang/rust PR 156867), and Kani 0.68.0's signature assertion is stale. Fixed in model-checking/kani commit f51993f "Don't ICE when rustc changes the return type of `catch_unwind`" (kani PR 4996, 2026-11-09); no Kani tag holds it yet. Kani main 9bf41c8 (2026-12-17), built from source (cargo build-dev, nightly-2026-11-23, CBMC 6.11.0 from the 0.68.0 install, which is the version main pins): the catch_unwind crate compiles, and the harness reports `catch_unwind is not currently supported by Kani` as a failed check (an unsupported construct, no ICE). The map harness compiles and runs (verification 17.9 s); its only failed check at unwind(3) is `unwinding assertion loop 0` in `<Fixed<u8, 16> as Vector>::from_bytes` (a 16-lane array loop that unwind 3 cuts, not a defect). At unwind(17) symex was still running at my 25-minute cap. Nothing committed.
Pushed: none
Tests: none run in the suite (no change); probes by hand: cargo kani 0.68.0 on the map crate and on the catch_unwind crate: both ICE at intrinsics.rs:243; Kani main 9bf41c8 on both: compile, verdicts as in Body
Gate: green
Deviation: To build items 2-3 (a Nikaia fix and a tests/compiler test) are not built: the fault is in Kani and is already fixed on its main, so by the supervisor's 2026-12-19 order the run reports the Kani commit, and the pin moves in a commit of its own once a Kani release holds f51993f
Found: none
Needs: #4167 (Kani mode: no harness reaches catch_unwind; Kani main still reports catch_unwind unsupported, so a release alone does not help)
Changelog: none
Issue: broke I7: the Found blamed Kani's intrinsic table for the map loop, but the map is not the cause: any std::panic::catch_unwind reached from a harness draws the same panic (5-line probe in Body); rules-gap: the issue gave no harness or crate for its probe, so the run built one from a test program's emitted Rust
Owner: none
Comment: none
Friction: the generated program crate refers to its package crate (`&::kmap::__NIKAIA_PLACES` in __NIKAIA_PLACES), so lifting it into a stand-alone Kani crate takes a hand edit; Kani's source build needs `git submodule update --init charon` before cargo build-dev
Disk freed: 2.6G of scratch Kani targets plus the 257M test place of the probe; target/nikaia-project-tests 568M; / 44G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #4167
Supervisor: 2026-12-20, the catch_unwind ICE of the map loop is gone on the lane tree since #4210 (391760332) and ccd06262; #2732 now asks for a CBMC verdict and does not wait for #4167.
Needs: none
