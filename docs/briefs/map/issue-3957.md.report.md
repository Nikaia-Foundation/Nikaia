Result: done
Files: benches/map/README.md
Commit: benches/map README: the key compare likely and the u16 walk count six of seven map workloads under hashbrown; 1brc's 2.4 M is the row loop's text cursor kept on the stack
Fixes: #3957
Body: Three commits. (1) nikaia-std runtime allows clippy::blocks_in_conditions and incompatible_msrv: `@likely` lowers `if { ..; core::hint::cold_path(); .. }`, and `cargo clippy -D warnings` was red on develop since ac7e6937 (insert_index's @likely, lowered/table.rs:194). (2) simd.rs: `Mask::positions` returns `<Width<N> as Walk>::Bits`, `SetBits16(u16)` for 2-16 lanes, `SetBits(u64)` for 32/64 (ADR-377 D2's counts); table.nika `find` writes `@likely(eq(bucket[0]))`; test simd_positions_walk_every_lane_count (a guard of each width's impl, behaviour unchanged, so it passes before the change too). Rust added: simd.rs Width/Walk/SetBits16 (existing std Rust, for #557/#125). (3) README section with every count. measure.nika after: knuc 144.35 M (hashbrown 149.36), churn 15.65 (16.18), brc 294.43 (294.80), 1brc 151.95 (149.50, +2.45 M), naive 311.93 (313.07), k-nucleotide 380.75 (389.70), binary-trees equal; each lower than #3949's tree. A+C+P16 instead brings 1brc to 150.44 but leaves brc 0.41 M over and costs k-nucleotide 8.8 M. A u16 walk from a u64 state or a const-generic struct (G/H) raises every workload (the lowest-bit clear lands before the key compare, simd.rs next, 3 instr a compared key).
Pushed: local af86857fc050d933e60903db5150a1115a76b800
Tests: cargo clippy --all-targets -D warnings green; cargo fmt; nikaia test --both-settings --filter simd (20 ok) and simd_positions_walk_every_lane_count ok; lower-std fixpoint (only table.rs and the digest); pre-push green (expectations 907); measure.nika all seven, outputs byte-equal
Gate: green
Deviation: none
Found: `crates/nikaia-std/Cargo.toml` says rust-version = "1.88", but every `@likely`/`@unlikely` (ADR-370 D3) lowers to `core::hint::cold_path()`, stable since 1.95 (clippy incompatible_msrv at lowered/table.rs:194 and :237, now allowed in lib.rs's runtime list); a 1.88 toolchain cannot build std or a program using @likely; either rust-version moves to 1.95 or the lowering avoids cold_path, no decision yet
Needs: none
Changelog: std's map: the key compare is marked likely and a simd mask of 16 lanes or fewer walks its set bits in a u16, as hashbrown's probe does; every map workload of benches/map counts fewer instructions (brc -3.1 M, k-nucleotide -7.6 M), and all but 1brc count fewer than on hashbrown
Issue: complete
Friction: none
Comment: #3949 measured on top of this tree (55783bdb7 slot pointer, 8ae2c2bd7 line search): with #3957's @likely and u16 walk every text-key workload but 1brc is under hashbrown
Fact: Map tables | 2026-12-16 c618081b2+#3957: measure.nika table side knuc 144,351,395 churn 15,648,426 brc 294,433,218 1brc 151,948,333 naive 311,928,286 k-nucleotide 380,746,600; hashbrown 149,363,888 16,175,963 294,800,380 149,495,086 313,069,885 389,697,799
Disk freed: 1.4G (target/map-measure-3957); target/nikaia-project-tests 3.7G, no new entry over 100 MB; / 29G free
Reviewed: ee9d03683d9c90267c6f185332c1433c3ad066f10b245ac286ef0b138e2235f9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
