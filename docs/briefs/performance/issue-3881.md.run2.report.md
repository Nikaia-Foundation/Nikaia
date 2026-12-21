Result: blocked
Pushed: none
Tests: probes only on target/fast/nikaia (built after HEAD's last crates/ commit): the issue's `Fixed[f64, 4]` `shuffle` probe gives NK1171 "integer lane's operation" (as the issue says); `a.shuffle_with(b, simd::Fixed::from([1, 2, 3, 4]))` on `simd::Fixed[u32, 4]` gives NK1171 "`.shuffle_with()` is in no declaration, ledger or description", exit 1
Gate: green
Deviation: none
Found: `shuffle_with` (ADR-377 D12) is not built on any lane, integer lanes included: `use std::simd` / `fn main() throws { let a: simd::Fixed[u32, 4] = simd::Fixed::from([1, 2, 3, 4]); let b: simd::Fixed[u32, 4] = simd::Fixed::from([5, 6, 7, 8]); let c = a.shuffle_with(b, simd::Fixed::from([1, 2, 3, 4])); println(f"{c.lane(0)}") }` gives NK1171 "`simd::Fixed` has no method called `shuffle_with`", exit 1, should print 2 (D12); traced: crates/nikaia-std/src/simd.rs has only `fn shuffle`, no file outside docs names `shuffle_with`; that build is open issue #3059
Needs: none (supervisor: #3059 is built in 2845a29e2)
Changelog: none
Issue: wrong I7: the Found's "`shuffle_with` (#3059) is integer-only too" is false, shuffle_with exists on no lane (NK1171 "in no declaration" on `Fixed[u32, 4]`), so all three To build items (the known test's `shuffle_with` on `Fixed[f32, 4]`, lowering `shuffle_with` on float lanes, the four-pair reduction with `shuffle_with`) wait for #3059; broke I4: the dependency on #3059 is not stated as `Needs #3059`
Comment: #3881 Blocked on #3059: `shuffle_with` (ADR-377 D12) is not built on any lane yet (NK1171 "in no declaration" on `Fixed[u32, 4]`), and every To build item here uses it. The float `shuffle` half (lift `"shuffle"` from `check_simd_integer_only` in crates/nikaia-compiler/src/check_simd.nika, not crates/nikaia-std/src/compiler/, and lower it in crates/nikaia-std/src/simd.rs `Fixed::shuffle`, which takes `Fixed<u8, N>` indices today) can be built in the same run once #3059 lands.
Friction: none
Disk freed: none; target/nikaia-project-tests 930M, / 38G free of 252G
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7

Supervisor: 2026-12-15: stale; this run predates 2845a29e2 (Fixes #3059, 15:20 UTC); on the current build `shuffle_with` on Fixed[u32, 4] prints 2 and on Fixed[f64, 4] works, float `shuffle` too; the issue is run again from a fresh brief.
