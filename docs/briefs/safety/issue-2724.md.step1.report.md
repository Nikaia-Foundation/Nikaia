Result: partial
Files: crates/unsafe/proven-index/src/lib.rs
Commit: proven-index: under cargo kani, the proof checks without their formatting
Body: CBMC ran out of memory on any loop of Kani-mode output that reads through proven::read or adds through proven::add: the debug_assert message's number formatting (read) and checked_add beside unchecked_add (add) blow up the propositional reduction. Under cfg(kani) the checks keep no message, and operation leaves the overflow check to Kani's own of unchecked_add. Without kani the crate is unchanged. Rust in the unsafe platform crate, for #557 / #125.
Part: #2724
Changelog: none
Reviewed: 29a3c874bb7a371e54e6ab572b9d9f59925156ea9bcd6c98b1c8911dda8d7913
Pushed: local 870680cfae886cdd2cc7cbd75aa018e28fdba4de
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
