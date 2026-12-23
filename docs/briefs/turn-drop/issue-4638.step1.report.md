Result: done
Files: crates/unsafe/task-block/src/lib.rs crates/unsafe/task-block/README.md crates/unsafe/task-block/Cargo.lock crates/nikaia-std/src/block.rs
Commit: task-block: a turn has up to four regions, for values whose lives cross
Body: ADR-327 D21, item 1 of the issue. block::region(k) swaps the block's turn fields with region k's parked ones, so bump_quick is unchanged; region_reset(k) empties k; Lives::start() is the guard of the part of a turn that uses regions, whose drop empties what was taken since. A region takes its first chunk when it is switched to, so a full budget leaves the cuts where they went. The lock file follows the winnow-grammar revision the manifest already pins.
Part: #4638
Gate: green
Changelog: none
Reviewed: 34b2d906b10dec49a15e175052a8875eb7c981b9213e093a366450d4ab159194
Pushed: local 7665917dfae123d7a69117eaccc73d52c3442074
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
