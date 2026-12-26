Result: done
Files: crates/unsafe/task-block/src/text.rs
Commit: Replace one ASCII byte by one in place without a search, as str::replace does (ADR-text-reuse-1 D4)
Body: Step 1 fedf8b2f (item 8): a trim or a cut at a text::Pos (after, before, between) pushed into the caller's list takes the dying local's buffer (given_cut), so the lowered given has no Keep and no put_viewed; the cause was late_pushed_cut counting the pushed cut's own temporary as a view beside the push. Step 2 (item 7): the measure showed x = x.replace(";", ",") in place at 1,969 M Ir against 1,405 M before 7826b125, since std's str::replace rewrites one ASCII byte by one with a byte map and replacen_in counted with memchr then searched again per match (a char needle `&';'` measured the same, 1,968 M, so not the cause); task_block::text::Needle::one_byte and a byte-for-byte path in replacen_in bring it to 1,341 M. Rust added: Needle::one_byte and the fast path in task-block (existing unsafe runtime, for #557 / #125).
Fixes: #1589
Tests: step 1: text_cut_pushed_reuses_buffer new, green --both-settings, FAILED on target/bins/6a66336b14dd/nikaia; 5 touched cut/replace programs green --both-settings; it text_tiers:: 58 passed; step 2: task-block lib 28 passed, text_replace_in_place and text_cut_pushed_reuses_buffer green --both-settings, callgrind 1,341 M Ir (was 1,969 M); clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Replacing one ASCII character by one in a text's own buffer rewrites the bytes where they stand, with no search: `x = x.replace(";", ",")` over 10^6 lines now costs 1,341 M instructions, below the copy before (1,405 M) and Rust's `str::replace` (1,368 M).
Issue: complete
Owner: none
Comment: #1589 Item 7, measured 2026-11-22 with callgrind, 10^6 lines `let mut x = f"key;value;{i};more;text"; x = x.replace(";", ",")`, opt-level 3, --cpu=x86-64: before 7826b125 (copy) 1,405 M Ir, 4,000,041 allocs, allocator self 771 M (55 %); in place as of 6a66336b 1,969 M Ir, 3,000,041 allocs, allocator 644 M; in place with the one-byte path (this run) 1,341 M Ir, 3,000,041 allocs, allocator 644 M (48 %); Rust in place (byte rewrite, rustc -O) 1,368 M Ir, 3,000,010 allocs, allocator 503 M (37 %). The remaining allocator share is the f-string's growth (realloc), shared by all four.
Friction: none
Disk freed: 1 MB scratch target and callgrind files; target/nikaia-project-tests 1.8G, / 7.7G free of 252G, no new cache entry over 100 MB
Reviewed: 3121507af8a38cd03872b5678209461dd31db94f0bf0e3866e2c44eba3047d97
Pushed: local ec9d1a1bc383b2655456292b3362c0a189241c14
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
