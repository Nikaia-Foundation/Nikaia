Result: partial
Files: scripts/check-unsafe-crates.sh .github/workflows/nikaia.yml crates/unsafe/proven-index/Cargo.toml crates/unsafe/proven-index/README.md crates/unsafe/proven-index/src/lib.rs crates/unsafe/proven-index/src/proofs.rs
Commit: proven-index: Kani's bounded proofs of every operation, and the CI job unsafe_kani
Body: `check-unsafe-crates.sh --kani` runs `cargo kani` on each crate with harnesses; the job `unsafe_kani` in nikaia.yml (Kani 0.68.0 pinned, bundle cached) runs it and gates `promote`. proven-index's `src/proofs.rs` (`cfg(kani)`, declared in `[lints.rust] unexpected_cfgs` instead of `allow(unexpected_cfgs)`): under each stated precondition the unchecked index or arithmetic equals the checked one, with no UB; 76 harnesses, one per operation and integer width, bounds in the README. 10 min locally.
Part: #2554
Reviewed: d6d7aede20dee9743e577d3d7c451594bc1c9bbf2980c4c20cf3d6519a0d2a1f
Pushed: local 16f4055cf890d8188e9253121a29e082bf164e30
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
