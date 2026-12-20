Result: done
Files: benches/game/fannkuch-redux/speed-unsafe.nika benches/game/game.nika benches/game/README.md tests/compiler/tests/bench_game_tsv.stdout
Commit: fannkuch-redux: speed.nika serves the unsafe row too, speed-unsafe.nika deleted
Fixes: #4301
Pushed: local ffef6faf0e3a931fc6058e55d25ded402c3bdbf2
Tests: simd_splat_repeated new, fails on the unfixed compiler (NK1245 twice), passes --both-settings; 34 simd/repeat/comptime_simd tests ok; bench_game_tsv ok; pre-push green (its expectations step had let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it red, red on $NIKAIA_OLD = HEAD too); clippy clean. game.nika -- fannkuch-redux: safe and unsafe rows `speed.nika` 77.0 instr / 1.654 mispredicted a permutation, 987 tokens, 0 unsafe (Rust #6 75.2, 1.02x); by hand at x86-64 181.5 (658,808,118 Ir; the deleted speed-unsafe.nika 183.5 there, 77.0 at v3 on the same HEAD 6976ecd80, 279,394,390 Ir against the safe 279,395,002); output equal at n 7, 10, 11.
Gate: green
Body: three commits: the compiler fix (a vector repeated in a list of vectors takes the element type, `[simd::splat(0); 16]` drew NK1245, check_core_list_repeat in check_core_args.nika), speed.nika (comptime tables, n bounded on both paths), and this one. v3's 76.0 target: the unsafe program itself counts 77.0 at this HEAD, and the safe one equals it to 612 instructions a run; the flip loop is the same.
Deviation: none
Found: The bounds walk does not keep an element bound for a local byte `Array` whose writes only move its own items, so fannkuch_bytes's `flip[j]` (j = k = flip[0]) keeps a check: `cmp dil,0x10; jae` each flip, 2 x 6.11 = 12.2 instructions a permutation at x86-64 (callgrind --dump-instr), the whole excess over the 174.2 control (181.5 counted). Probe (`target/fast/nikaia check --bounds b.nika`, HEAD+e9fd94f7): `fn main() throws {\n\tlet mut flip: Array[u8, 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]\n\tlet t = flip[3]\n\tflip[3] = flip[0]\n\tflip[0] = t\n\tlet k = flip[0] as i64\n\tprintln(f"{flip[k]}")\n}` gives `7  flip[k]  checked: no fact bounds what it reads - a counter, a loop, a length, or one list as long as another (#432, #383, #388)`; it should be proved, as ADR-377 D10 (c0f9ede99, #4299) proves `v.lane(i)` of a let-mut byte vector whose assignments keep its lanes' bound; the Array twin of that rule is not in ADR-377 D10, no decision yet; suspected: lanes_at_most/lanes_of_a_mut in check_simd.nika cover only simd::Fixed, check: whether an `Array[u8, N]` element fact reaches bounding_range_shaped in bounds_walk.nika.
Needs: none
Changelog: Benchmarks - fannkuch-redux needs no unsafe program: the safe speed.nika counts 77.0 instructions a permutation at x86-64-v3, as speed-unsafe.nika did, and serves both rows.
Issue: wrong I5: the v3 target 76.0 was the unsafe program's figure at 4d56137e6, it counts 77.0 at 6976ecd80 measured the same way, so "at most 76.0" no longer holds for either program; broke I7: "#4299's proof" is unmarked as the cause of the x86-64 cost, which is `fannkuch_bytes`'s `flip[k]` on an Array, a rule #4299 did not build
Comment: #4299 the fannkuch flip loop at x86-64-v3 has no check left on `REVERSE[k]` with the tables comptime (#4301); the byte-Array path at x86-64 keeps one on `flip[k]`, filed separately
Friction: a `cat > FILE 2>/dev/null` slip in my own edit command waited on stdin for 10 minutes; `nikaia test --skip` (the brief's cargo flag) is not a nikaia test flag and the run printed nothing
Disk freed: scratch probes removed; target/nikaia-project-tests 828M, / 48G free, no new cache entry over 100 MB
Reviewed: 7fe12ab57bf5a894ee20eb51166ee3218468f8093ce9e0c628d85d899f70a347
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
