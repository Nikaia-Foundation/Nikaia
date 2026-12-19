Result: done
Files: scripts/check-unsafe-crates.sh .github/workflows/nikaia.yml crates/unsafe/{proven-index,ref-or-box,low-bits,checked-text,text-key}/{Cargo.toml,README.md,src/lib.rs,src/proofs.rs}
Commit: 16f4055c proven-index proofs + CI job unsafe_kani; 95c2dceb ref-or-box proofs, low-bits bzhi fuzzed; aa0d078d checked-text, text-key proofs (Fixes #2554)
Body: `check-unsafe-crates.sh --kani` runs `cargo kani` in each crate under crates/unsafe/ whose src holds a `kani::proof`; job `unsafe_kani` (Kani 0.68.0 pinned, cached) gates `promote`; `cfg(kani)` is declared in each crate's `[lints.rust] unexpected_cfgs`; each README has a "Kani's proofs" table with the harness bounds.
Fixes: #2554
Pushed: local aa0d078d
Tests: cargo kani on 2026-12-18: proven-index 76/76 in 10m15s; ref-or-box 3/3 in 2s; text-key 5/5 in 2m18s; checked-text 4/4 (check at 8 bytes 3m47s, owned at 8 bytes 3m23s, whole crate about 17 min); weakened preconditions on scratch copies, not committed, each FAILED as they should: proven-index read with `at <= len` and u8 add without its assume; ref-or-box with 1-byte alignment and u8 (`ptr::eq(back, at)`); checked-text with no end-boundary test (`reference(&bytes[from..until]) == Ok(())`); fmt, clippy (with and without features) and tests clean per crate; pre-push green. The whole `--kani` script was not run in one go; it runs the same commands per crate.
Gate: green
Deviation: low-bits has no Kani harness: Kani 0.68 refuses the `llvm.x86.bmi.bzhi.{32,64}` intrinsic (unsupported construct), so the equality is a fuzzed test as the issue allows; the portable path (nikaia-std num.rs, no unsafe) is not Kani-checked. checked-text: `CheckedRun` is proved up to 4 bytes (8 bytes ran CBMC out of 15 GB); the chunked check has no harness, since `chunks(char_boundaries(..))` against `from_utf8` ran CBMC out of memory at 4 bytes and 2 chunks (symbolic n, or n=2 concrete), so its tests remain its check.
Found:
Needs:
Changelog: CI: Kani proves the unsafe crates. New job unsafe_kani runs `check-unsafe-crates.sh --kani` before promote. It proves proven-index's operations, ref-or-box's round trip and one-word layout, checked-text's agreement with from_utf8 (check, owned and OnDemand up to 8 bytes, CheckedRun up to 4), and text-key's bytes for each key type. low-bits' bzhi is fuzzed instead, because Kani cannot model it.
Issue: complete; I3's "up to 8 bytes" holds for check, owned and OnDemand, but not for CheckedRun (4 bytes) or the chunked check (memory)
Owner:
Comment: #784 Kani now runs in CI (job unsafe_kani) on proven-index, ref-or-box, checked-text and text-key; low-bits is fuzzed because Kani 0.68 lacks the bzhi intrinsic.
Friction: CBMC ran out of memory on checked-text harnesses that took symbolic-length `to_vec` or byte comparisons, about 40 min of runs; pointer identity instead of memcmp brought the owned harness to 3m23s at 8 bytes.
Disk freed: 306M of crates/unsafe/*/target/kani plus the /tmp scratch copies; target/nikaia-project-tests 447M; / 48G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Supervisor: 2026-12-18: accepted. low-bits fuzzed as the issue allows (Kani 0.68 has no bzhi); the bounds of CheckedRun and the chunked check are CBMC memory limits of the tool, like #2732, not a prover defect. Changelog line narrowed to the bytes actually proved.
