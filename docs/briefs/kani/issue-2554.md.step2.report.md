Result: partial
Files: crates/unsafe/low-bits/README.md crates/unsafe/low-bits/src/lib.rs crates/unsafe/ref-or-box/Cargo.toml crates/unsafe/ref-or-box/README.md crates/unsafe/ref-or-box/src/lib.rs crates/unsafe/ref-or-box/src/proofs.rs
Commit: ref-or-box: Kani's proofs of both sides; low-bits: the bzhi equality fuzzed, which Kani cannot model
Body: ref-or-box's `src/proofs.rs` (`cfg(kani)`): a reference or a box put in comes back as the same side at the same address, the box is freed once, and `Option<RefOrBox>` is one word; 3 harnesses, bounds in the README. low-bits: Kani 0.68 does not model `llvm.x86.bmi.bzhi.*` (an unsupported construct), so, as #2554 allows, the equality of `bzhi` with the mask definition is a fuzzed test (4096 xorshift64 words plus edge words, every index, both widths); its README says why there is no harness.
Part: #2554
Reviewed: 333ba97675ee69cd299828dccd26fd417429bbbed35502a611364ae414d5aca2
Pushed: local 95c2dceb02762bf499d5e3ddcea1635eadee8d40
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
