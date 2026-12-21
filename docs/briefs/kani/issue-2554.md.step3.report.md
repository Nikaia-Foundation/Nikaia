Result: done
Files: crates/unsafe/checked-text/Cargo.toml crates/unsafe/checked-text/README.md crates/unsafe/checked-text/src/lib.rs crates/unsafe/checked-text/src/proofs.rs crates/unsafe/text-key/Cargo.toml crates/unsafe/text-key/README.md crates/unsafe/text-key/src/lib.rs crates/unsafe/text-key/src/proofs.rs
Commit: checked-text, text-key: Kani's proofs that the check is from_utf8's and the bytes read back are the input's
Body: checked-text's `src/proofs.rs` (`cfg(kani)`): `CheckedText::check` of borrowed and owned bytes and `OnDemand::text` accept exactly when `std::str::from_utf8` does, at its `valid_up_to`, and hand back the input's own bytes, for every byte string up to 8 bytes; `CheckedRun` hands out only text inside its checked stretch (up to 4 bytes). text-key's: the bytes read back are the key's own for each key type (str, String, Box/Rc/Arc<str>, Cow, [u8], Vec<u8>, Box<[u8]>, up to 4 bytes), others read as none. Both READMEs state the bounds; the chunked check has no harness (CBMC ran out of 15 GB at 4 bytes, two chunks), its tests stay its check.
Fixes: #2554
Reviewed: 067feb86ee777950a455c3574ce76d1027a01b8cce08b8cda9e6dede99948b3b
Pushed: local aa0d078d1e712fa48611baa0921ba338541485fc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
