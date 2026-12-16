Result: partial; items left: 2 (no table.nika change brings brc, 1brc and naive under hashbrown together) and 3 (the seven counted with a change applied)
Files: benches/map/README.md
Commit: benches/map README: hashbrown's probe written whole brings the three text-key workloads within 0.4-1.3 M of hashbrown, and the slot pointer costs naive its line search
Part: #3915
Body: Counted 24 variants of the table side (std copy, `measure.nika`'s build and callgrind, outputs byte-equal) on brc, 1brc and naive. @likely on eq and the empty test plus a u16 bit walk (hashbrown's find_inner whole) give 300.31/150.73/370.78 M against hashbrown's 294.80/149.48/370.13 M; the occupied entry holding the slot pointer instead of the distance gives 295.21/150.44 M on brc/1brc but 393.39 M on naive. Traced by LLVM's GVN remarks and the pre-GVN IR: and_modify's stores through the 10-input phi of slot pointers clobber lines()' CharSearcher loads (str/iter.rs:646, :680), so naive calls bcmp every row. The searcher's stack slot is never captured. Raw, NonNull and end-of-element pointers alike; the entry built per key class does not help either. Nothing applied to table.nika or map.rs: no variant lowers all three, and the word-key workloads were not counted on any. Item 1 was built by the earlier run (c451cee14).
Pushed: local ce8c3d42d12cb3c59402b635a09e3496671b14bd
Tests: pre-push.nika green (adr-refs, badges, version); README only, no code changed, no compiler test touched; outputs of every counted variant byte-equal to the hashbrown side (md5 of stdout)
Gate: green
Deviation: item 2 not built: the change that meets brc and 1brc (slot pointer in the entry) costs naive 23 M through an LLVM alias miss, and the change that meets naive (A+C+P16) leaves brc 5.5 M over; item 3 not built, since nothing was applied
Found: none
Needs: supervisor decision: whether naive's line search may be made robust outside the map (std's `Text.lines()` lowering to Rust's `str::lines()`, whose CharSearcher keeps a dynamic `[u8; 4]` needle) so the slot-pointer entry can be applied, or the slot pointer kept out and brc's 5.5 M gap accepted under another plan
Changelog: none
Issue: wrong I7: the issue says the extra instructions are register pressure from values the compare holds live across the probe loop; the counts show the probe written as hashbrown's whole comes within 0.65 M (naive) and 1.25 M (1brc), while brc's gap is the entry's distance (`end` and the distance live through and_modify), and the slot pointer that removes it breaks naive's `lines()` search through a GVN alias miss, not the compare
Comment: #3920 On the map table, `@likely` on the probe's key compare and empty test, together with a u16 bit walk, count brc/1brc/naive 300.31/150.73/370.78 M against hashbrown's 294.80/149.48/370.13 M (benches/map/README.md, 2026-12-16 section); either weight alone raises brc or 1brc.
Friction: `nikaia build` drops `-Cremark` output: getting LLVM's GVN remarks took a hand-made cargo project around the generated `bench.rs` (`cargo rustc -- -Cremark=gvn -Zremark-dir` with RUSTC_BOOTSTRAP=1)
Disk freed: 2.1G (scratch variants under /tmp/issue-3915); target/nikaia-project-tests 2.7G, / 30G free; new cache entry over 100 MB: rlib/df8bcfe6… 410 MB
Reviewed: ed23b674d210114d8c86c86c5c532f6441daafb1a6193db95700b26801456057
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-16: accepted as partial. Decision on Needs: std's line search becomes std's own Nikaia iterator, filed as "std's own line search: Text.lines() as a Nikaia iterator, so the map can keep the slot pointer" (#3949), which also applies the slot-pointer entry and counts all seven workloads (items 2 and 3 move there).
