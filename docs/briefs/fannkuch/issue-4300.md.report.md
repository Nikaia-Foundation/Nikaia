Result: done
Files: crates/nikaia-compiler/src/check_consts.nika crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/check_shapes.nika crates/nikaia-compiler/src/check_simd.nika crates/nikaia-compiler/src/dump.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_consts.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/check_shapes.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered/dump.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/simd.rs tests/compiler/tests/comptime_simd_fixed.nika tests/compiler/tests/comptime_simd_fixed.stdout tests/compiler/tests/comptime_simd_lookup.nika tests/compiler/tests/comptime_simd_lookup.stdout tests/compiler/tests/comptime_simd_lookup_outside.nika tests/compiler/tests/comptime_simd_lookup_outside.stderr
Commit: A comptime simd::Fixed crosses as its lanes, and its lanes prove a lookup's index (ADR-311 D17, ADR-377 D10)
Body: Items 1 and 2 in one commit (one build cycle; they share the comptime binding in check_core_comptime.nika). Crossing: `dump.nika` writes a `simd::Fixed[T, N]` as `(l …)` of its lanes read with `lane(i)` (`dump_lanes`), so a vector alone, in a list or `Array`, or in a struct field crosses; the existing `(l …)` decoder needed no change; `written_below` (check_consts.nika) writes a list whose declared type is a `simd::Fixed` as `simd::Fixed::from([…])`, and `rust_constant_type` (check_shapes.nika) spells it `simd::Fixed<T, N>`; a comptime with no declared type writes against the found type when it holds a vector. Proof: a comptime whose type is a byte vector or a list/Array of them at any depth gets `lanes_at_most` = the most number the build computed (`check_simd_byte_vectors`, `check_simd_most_built`). Rust added (for #557 / #125): `Fixed::from` in crates/nikaia-std/src/simd.rs is now `const fn`, one word, since a Rust `const` cannot call a plain fn. nikaia.proofs carries lower-std's records of the new loops.
Fixes: #4300
Tests: new comptime_simd_fixed, comptime_simd_lookup (the issue's probe, prints 0), comptime_simd_lookup_outside (NK1298 "can be 16"); the first two refused with NK1127 (and NK1298) on $NIKAIA_OLD; probe of an undeclared `comptime V = one()` used as a lookup index and a struct field `simd::Fixed` printed `40 3 7`; `nikaia test --filter comptime --filter simd --filter grammar_run --filter build_time` 80 passed; clippy clean; lower-std fixpoint; pre-push expectations: let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it red, both red on $NIKAIA_OLD too (develop)
Gate: green
Deviation: crates/nikaia-std/src/simd.rs changed although the issue lists it as not changed: `Fixed::from` became `const fn` (no other change), because a crossed value is a Rust `const` and `simd::Fixed::from([…])` there needs a const fn (E0015); the reader is check_consts.nika's `written_below`, not a decoder of `(l …)`, which already reads lanes as a list
Found: none
Needs: none
Changelog: Build-time values - A `comptime` constant can be a `simd::Fixed[T, N]`, or a list, `Array` or struct field of them: it crosses as its lanes and arrives as `simd::Fixed::from([…])`, and a byte table computed so proves a lookup's index without `& simd::splat(15)` (ADR-311 D17, ADR-377 D10, #4300).
Issue: wrong I3: "Not changed: crates/nikaia-std/src/simd.rs" cannot hold, since a crossed value is a Rust `const` and `Fixed::from` was no `const fn`; "the reader of the dump builds simd::Fixed::from" is the writer `written_below` in check_consts.nika, the `(l …)` decoder needs no change
Owner: none
Comment: none
Friction: the first build cycle's background run was lost with the interrupted session, so lower-std and the build ran again
Disk freed: none (target/nikaia-project-tests 776M, / 50G free, no new entry over 100 MB)
Reviewed: 4611e33439bd796018b3f6ac087a84565ac6710db74b572d8f54c8cf154cf09c
Pushed: local 54609beee8983637a8127da3d9b6fb2365ba4dae
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
