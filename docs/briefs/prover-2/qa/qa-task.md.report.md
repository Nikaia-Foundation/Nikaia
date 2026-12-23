Result: done
Files: crates/unsafe/task-block/src/list.rs
Commit: task-block: a list's extend takes std's path only for elements that can vectorize
Body: brc.nikaia counted 16,301,881 against 16,120,481 (+1.13 %). The cause is not the lane's walk: aaa92735bb (on develop) compiled a second loop into every list's extend, after which brc's fallible collect was no longer inlined as before. The std path is now compiled only for elements of at most 8 bytes with nothing to drop, so byte lists (k-nucleotide) keep it; lists of wider or dropping elements push one at a time again. brc.nikaia 16,235,663 (+0.71 %).
Fixes:
Pushed: local fd324238b445cfddd7a8c0834791da0187c9d034
Tests: perfgate --only brc.nikaia,check.gate,check.chain green (brc +0.71, check.gate -0.76, check.chain -0.71); cargo test -p task-block 30 passed; check-unsafe-crates.sh task-block (Miri) green; clippy, fmt, pre-push. k-nucleotide not re-measured (its u8 extend takes the same path as before). Full suite not run.
Gate: green
Deviation: the change is in existing Rust (task-block), which has no Nikaia form
Found: none
Needs: none
Changelog: A list's extend no longer makes programs that collect strings or views count more instructions; byte lists keep the vectorized path
Issue: complete
Friction: none
Disk freed: none (test cache 1.8G, 31G free)
Reviewed: 5a0e63eadcbe3f1e8c3cb4018ad06cf97b0fa5720ba54a21d7a92567135723a1
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
