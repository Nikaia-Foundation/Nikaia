Result: done
Files: crates/unsafe/byte-window/Cargo.toml crates/unsafe/byte-window/Cargo.lock crates/unsafe/byte-window/README.md crates/unsafe/byte-window/src/lib.rs crates/nikaia-std/Cargo.toml crates/nikaia-std/src/io.rs Cargo.lock docs/specification/adr/adr-218.md tests/compiler/tests/stdout_text_and_bytes_fill_the_buffer_in_order.nika tests/compiler/tests/stdout_text_and_bytes_fill_the_buffer_in_order.stdout
Commit: stdout: a print of text or bytes is a compare and a copy into the thread's buffer (ADR-218, ADR-platform-layer-v1)
Body: The thread's 64 KiB buffer's memory lives in a new unsafe crate byte-window (ADR-218 D4 row, README of every unsafe, cargo test, clippy, miri stacked and tree borrows green): a const thread-local Window whose open room takes a text or Bytes print as one compare and a memcpy; formatted prints close it for the call and format into it (put_in); every other path borrows the memory into Buf (OutBorrow, Lent) and gives it back. A full window goes out with the new piece in one writev (Fd::write takes an array, no Vec); a piece of 4 KiB or more is never copied (put_long); Room grows its initialized length lazily, no 64 KiB memset. New Rust for #557 / #125: crates/unsafe/byte-window (4 unsafe blocks) and the platform-side changes in nikaia-std/src/io.rs.
Fixes: #3838
Tests: byte-window cargo test 7+1, clippy, miri stacked and tree borrows green; cargo test -p nikaia-std --lib io:: ok; nikaia test --both-settings --filter stdout 11/11 (new stdout_text_and_bytes_fill_the_buffer_in_order), --filter print 30/30, --filter output 1/1, --filter whole 30/30 (a_conversion_to_a_whole_number_names_the_element_it_reads failed once "settings disagree", passed on rerun, untouched by this change); cargo clippy --all-targets clean; the new test checks order, not cost, so it passes on the old std too
Gate: green
Deviation: bytes64's program total is 18,605,497 Ir against ref64c's 18,602,979 (+2,518, the Nikaia runtime's start outside main); main inclusive is 18,185,488 against 18,185,068 (+420 over 1M prints), so the per-print cost meets the reference; item 3 (whole fast path) is left for its own issue, it waits for #3835, #3836, #3837
Found: none
Needs: none
Changelog: Standard output: a print of text or Bytes costs what a tuned 64 KiB BufWriter does (18.6M instructions for 1M 64-byte prints, was 33.0M), a 64 KiB piece goes out uncopied (0.49M, was 3.88M), formatted println no dearer (380.0M, was 380.1M)
Issue: complete
Comment: #3838 Measured 2026-12-14, callgrind Ir, stdout into a pipe, NIKAIA_RUNTIME_CONFIG blocking, base 5b0f8e3ad plus this commit, probe built with the [build] LTO table: bytes64 (1M print of 64-byte Bytes) 33,010,935 -> 18,605,497 (ref64c BufWriter 64 KiB 18,602,979; main inclusive 18,185,488 vs 18,185,068); text64 34,016,820 -> 19,604,535 (reftext 37,630,632); big (100 x 64 KiB Bytes) 3,884,702 -> 494,871 (refbig 474,588, target 0.52M); fmt64 (1M println f"...") 380,124,746 -> 380,042,248; mixed (500K println f + print 64 B) 204,061,958 -> 197,325,043. Item 3 (whole fast path) is a follow-up that waits for #3835, #3836 and #3837.
Friction: inlining is fragile: storing cur after the memcpy cost 12 Ir per println (three callee-saved registers), and two harmless-looking reshapes of the flush path (an explicit emptied, a two-arm writev) cost 20K to 30K Ir each; only callgrind on the built probe shows it
Disk freed: crates/unsafe/byte-window/target 20M; target/nikaia-project-tests 1.3G, / 7.2G free (82% used), no new cache entry over 100 MB
Reviewed: 8846121c9abed618af8b9614aec95f15fd5fa23af4b041161bb3ccabffd36f9c
Pushed: local ed37c366fe29efc3a40e997a68b5d1b29ec05f28
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-14: auto-accepted (Result/Deviation as written)
