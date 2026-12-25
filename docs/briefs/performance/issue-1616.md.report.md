Result: done
Files: benches/game/Cargo.toml benches/game/README.md benches/game/game.nika tests/compiler/tests/bench_game_tsv.nika tests/compiler/tests/bench_game_tsv.stdout benches/game/mandelbrot/speed.nika benches/game/mandelbrot/rust-4.rs benches/game/mandelbrot/c-6.c benches/game/mandelbrot/cpp-4.cpp
Commit: benches/game: mandelbrot counted against the fastest Rust entry, 81.9 instructions a pixel against Rust entry 4's 82.0
Fixes: #1616
Body: benches/game/mandelbrot/speed.nika holds eight pixels in one simd::Fixed[f64, 8] and follows Rust entry 4's iteration (49 steps after the first, the escape test every fourth step, skipped after a byte with a pixel inside), so the 2000x2000 PBM is the same byte for byte (md5 520440dc03a35e6a4905061229e99a45) for Nikaia, Rust entry 4, C gcc 6 and C++ g++ 4, copied from the game's pages of 2026-12-15 with their headers and links; game.nika counts it per pixel, the README lists it, bench_game_tsv takes its rows.
Pushed: local bc535ee9e2b79294324a273b38d1535f5c7338a1
Tests: `nikaia run benches/game/game.nika -- mandelbrot` (45 s): per pixel, checks off, safe and unsafe row speed.nika 81.9 instructions, 0.076 mispredicted, 462 tokens, against Rust entry 4 82.0, 0.080, 1311 tokens, ratio 1.00; all four programs print the same bytes; `nikaia test --filter bench_game` in tests/compiler 2 passed (bench_game_tsv re-blessed: mandelbrot's rows added); pre-push green; nikaia fmt leaves the .nika files unchanged
Gate: green
Deviation: the table has no overflow-checks-on row: game.nika now counts every program with checks off only (#3476's frame), so item 4 is built as the harness does it today
Deviation: no Go, Java, C#, Ada or Python entry of mandelbrot for the --time full run: the game's pages now list graalvmaot and csharpaot, not the 2022 mirror's languages the README's other rows use; the problem runs without others as json does
Found: none
Needs: none
Changelog: benches/game: mandelbrot is counted against the fastest Rust entry (entry 4) and C and C++ entries; Nikaia's simd::Fixed[f64, 8] program counts 81.9 instructions a pixel, Rust 82.0
Issue: broke I7: item 4 asks for rows with overflow checks on and off, which the harness reshaped by #3476 no longer prints; the issue predates that change
Comment: #1611 mandelbrot (#1616) is in game.nika: per pixel at 2000x2000, checks off, Rust entry 4 (safe, autovectorised arrays, threads) 82.0 instructions, Nikaia speed.nika (simd::Fixed[f64, 8]) 81.9 (1.00x); C gcc 6 and C++ g++ 4 give the same image. Every sub-issue's program is now in the table.
Friction: none
Disk freed: none; target/nikaia-project-tests 555M, / 49G free; new cache entry over 100 MB: rlib/df8bcfe6 518M; target/game-bench 67M
Reviewed: 1d9bc0719544db0263aa85d506cad9fb4fc07d1fb586f55adb042afc3146b1f2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
