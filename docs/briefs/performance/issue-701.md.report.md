Result: partial: items 1 and 2 were already built on develop and nothing was committed; item 3 is #718's (ADR-373 D2, owner comment 2026-10-19), and #718's commit closes this issue
Files: none
Commit: none
Body: item 1: `Needle for u8::first_in` (byteset.rs) calls `memchr::memchr` and is `#[inline]`, as are both `find`s in bytes.rs; tests/compiler/tests/bytes_a_buffer_is_read_found_and_compared.nika checks a needle at every offset 0..<64 in 64 bytes, from every start. Item 2: `#[inline]` is on the `At` impls for Range/RangeFrom/RangeInclusive (index.rs) and on `Span::at` (range.rs). Item 3: `From<Vec<u8>> for Bytes` is `Bytes::from_owner(bytes)`, which copies nothing (ADR-373 D2), but no test checks the buffer's pointer, and #718 is not closed (`git log -400 --grep='Fixes #718'` finds nothing)
Pushed: none
Tests: bytes_a_buffer_is_read_found_and_compared ok on target/fast/nikaia (the binary is no older than any crates/ commit); benches/brc/brc.sh not run, since nothing changed
Gate: green
Deviation: none
Found: none
Needs: #718
Changelog: none
Issue: broke I13: none of the three To build items was marked done or absorbed by the commits that built them (memchr in byteset.rs, #[inline] on the range At impls, Bytes::from_owner for Vec), so a run spent its start finding that the issue was already built
Owner: none
Comment: #718 The commit that finishes this issue should also say Fixes #701: #701's items 1 (memchr find) and 2 (inlined range At and Span::at) are already on develop, and its item 3 (Bytes::from(Vec) copies nothing) is this issue's ADR-373 D2. It still needs a test that the buffer's pointer is unchanged after Bytes(v)
Friction: none
Disk freed: none; target/nikaia-project-tests 2.1G, / has 12G free, no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-20: accepted; items 1-2 are on develop, item 3 goes with #718, whose commit says Fixes #701.
