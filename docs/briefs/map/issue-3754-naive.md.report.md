Result: partial: What is left 1 and 2 built (cause traced, one cause fixed); 3 and 4 stop at the 5 % rule: naive +6.5 % and std_map brc +5.4 %, so the switch stays off develop
Files: crates/nikaia-std/src/runtime/table.nika crates/nikaia-std/src/runtime/lowered/table.rs crates/nikaia-std/src/runtime/lowered.rs benches/map/README.md
Commit: std's map table keeps its growth out of line, as hashbrown's does
Part: #3754
Body: naive's per-row memcmp is bcmp from CharSearcher::next_match (core str/pattern.rs:463) under Lines::next at `for line in data.lines()`: in the switched build the table's growth path (insert_grown, reserve_rehash, resize, rehash_in_place) was all inlined into __nikaia_main, so the lines() state went to the stack and the searcher's utf8_size stopped being a constant. hashbrown keeps reserve_rehash `#[cold] #[inline(never)]`. table.nika now marks insert_grown and reserve_rehash `@inline(never)`: naive with the switch goes from 407,377,054 to 394,065,927 Ir (hashbrown 370,133,140), with no bcmp call. Turning find/find_or_insert_index/insert/insert_at into `@inline` hints changes nothing (394,065,927 again). The +23.9 M left has the same branch count as hashbrown's build (88.57 M), so it is straight-line work: the loop keeps the lines() state and the entry flag on the stack, and and_modify works out the bucket address from the index again, where hashbrown keeps the Bucket pointer. All seven workloads: knuc +0.5 %, churn +3.2 %, std_map brc +5.4 %, 1brc +3.9 %, naive +6.5 %, k-nucleotide +0.5 %, binary-trees 0. Figures and method are in benches/map/README.md. --bounds of table.nika: 23 of 24 indexes (reference 15 of 21); --asserts: 216 of 216.
Pushed: local 224cfaf1df7453ab44184ee005c8b90ff5373fb3
Tests: check --bounds and --asserts of runtime/table.nika unchanged (23/24, 216/216); lower-std fixpoint clean; pre-push green (expectations 867); no map test touched, because develop's map.rs does not use the table yet; the switched build's outputs match hashbrown's byte for byte on all 7 workloads (callgrind, md5)
Gate: green
Deviation: What is left 3 (switch applied, hashbrown leaves Cargo.toml) not built: naive +6.5 % and std_map brc +5.4 % are past the 5 % line, so by item 4 the switch stays off develop
Found: none
Needs: supervisor decision: the next tuning step for the switch. The table's `find` could hand back the bucket pointer, as hashbrown's `Bucket` does, so the entry stops working it out again, and fewer values would live across the map call in naive's loop; or the 5 % rule could be weighed for naive and std_map brc
Changelog: none
Issue: rules-gap: What is left 1 asks for the caller of memcmp but gives no way to read Rust core's lines: callgrind_annotate needs rust-src (`rustup component add rust-src`) and the /rustc/<hash> paths rewritten, which cost about 6 turns; wrong I7: the State's "the rise is in str/pattern.rs, str/iter.rs, cmp.rs" does not come from the table's lookup code: it comes from the growth path being inlined into the caller's loop
Comment: none
Friction: the earlier runs' measuring script and inputs existed only in /tmp/claude/issue-3754-tune and the switch only on the local branch wip/3754-map-on-table; a benches/map/measure.nika in the repository would have saved the setup
Disk freed: scratch sysroots and projects in /tmp/claude/issue-3754-naive; target/nikaia-project-tests 2.0G, 17G free, no new cache entry over 100 MB
Reviewed: 54d31dc6c145e3a219d99672189469c155e932d62ec71b4eafe0d6a9860ddc13
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-15: accepted. The 5 % rule stands; next round (#3754 bucket): find hands back the bucket, as hashbrown's Bucket, so the entry stops working the address out again; the measuring script goes into benches/map/measure.nika.
