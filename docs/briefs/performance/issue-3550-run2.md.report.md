Result: done
Files: benches/brc/README.md
Commit: 1brc: the checks left on a row of examples/1brc.nika, counted at winnow-grammar 9562bd0 and da60154
Body: Measured only, no code changed: the pin to winnow-grammar da60154 (the earlier commit "winnow-grammar pinned at main da60154") already removed the scan's checked take. Hot function of examples/1brc.nika (objdump -l + callgrind --dump-instr): at 9562bd0 two jumps to the split_at "mid > len" panic, one executed 1,000,000 times (the scan take's cmp;ja), the other (sub;jb) never; at da60154 one jump left (the dec read's fallback for a digit run the branch-free read does not take), executed 0 times. Ir 151,533,935 -> 142,001,688 (151.5 -> 142.0 a row), mispredicts 1,021,502 -> 781,653, outputs equal; the old pin built by a cargo shim that rewrote the generated manifest's rev (the rev is baked into the compiler via env!). The check list and the table go into benches/brc/README.md, new section "The checks left on a row of examples/1brc.nika".
Fixes: #3550
Tests: none run (doc change only); pre-push green (index, fmt, adr-refs, badges, version); callgrind counts on the 1M-row input at both pins, both outputs md5 afaaf7a4
Gate: green
Deviation: The *Done when* asked for "the two split_at branches" to be gone from the hot function. One is gone. The other is still in the function, on the cold fallback of the dec read, and runs 0 times a row. It was cold at 9562bd0 too, so only one check ever ran a row.
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the comment of 2026-12-11 counted two split_at checks a row in the scan's take, but at 9562bd0 only one ran a row (cmp;ja, 1,000,000 times); the sub;jb lies on the dec read's cold path and ran 0 times
Comment: #3548 examples/1brc.nika at winnow-grammar da60154 (1M rows, 1 codegen unit): the dec[i32] read runs branch-free on every row; its fallback still holds a checked split_at (sub;jb to "mid > len"), executed 0 times on measurements-1000000.txt.
Friction: the generated program manifest takes winnow-grammar's rev from env!("NIKAIA_RUNTIME_WINNOW_GRAMMAR") baked into the compiler, so a before count at an older pin with the HEAD binary needs a cargo shim on PATH that rewrites target/nikaia/build/bench/Cargo.toml; NIKAIA_SYSROOT with the old Cargo.toml/Cargo.lock alone fails with two winnow_grammar crates (NK1343)
Disk freed: 138 MB of scratch build dirs; target/nikaia-project-tests 1.4G, / 21G free, no new cache entry over 100 MB
Reviewed: 21f78df5fc683b729be255b6c6d3f658c882cac358560e05fe38342ee1032d15
Pushed: local 0f9e45e8f5d171a6cf79b2111ac72d152a8c5718
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
