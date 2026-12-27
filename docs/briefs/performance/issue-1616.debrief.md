1. **Most turns:** working out the harness's shape today. Since the issue was written, `game.nika` has gained safe and unsafe rows, C and C++ entries and other languages. I also spent a few turns getting the entries' sources out of the game's HTML pages: the `<pre>` blocks, HTML entities and a byte-order mark at the start of the C and C++ files.
2. **Looked up:** I had to look up the mask API in ADR-377 (D3, D5, D9). A mask has no `bits()`, and lanes are read with `lane(i)`. I also had to find the `Game`/`Entry` fields, the C/C++ flag convention, and the `bench_game_tsv` test that lists the problems. A note in the brief like "add a `Game` like reverse-complement's, add the name to `bench_game_tsv`'s case list and re-record it" would have covered most of that.
3. **Checks:** `game.nika -- mandelbrot` (45 s, the real proof), `nikaia test --filter bench_game`, `pre-push`, and `nikaia fmt` on a scratch copy. None were wasted. A `sleep` I tried was blocked, which cost one turn.
4. **One change:** a performance-lane brief for `benches/game` should list the files every new problem touches: `game.nika` `games()`, `Cargo.toml` `[[bin]]`, the README's two tables, and `bench_game_tsv` (both the `.nika` and its `.stdout`).
5. **What the issue lacked:**
   - broke I7: item 4 asks for rows with overflow checks on and off, which the harness reshaped by #3476 no longer prints.
   - broke I7: item 1's "plain plus speed" programs are now "safe plus unsafe".
   - rules-gap: no rule asks an old benchmark issue to be re-synced with its harness when the frame changes.
   - knowledge: Measuring | The game's site now ranks other languages as graalvmaot and csharpaot, unlike the 2022 mirror the README's other-language entries come from.
6. **Facts for the next builder:**
   - Fact: Measuring | A new `benches/game` problem needs a `Game` in `games()`, a `[[bin]]` in `benches/game/Cargo.toml`, its README rows in both tables, and its name in `tests/compiler/tests/bench_game_tsv.nika`'s case list, then `--bless`.
   - Fact: Measuring | Benchmarks Game C and C++ sources extracted from the HTML page start with a UTF-8 byte-order mark; strip it with `sed 's/\xEF\xBB\xBF//'`.
7. **For the next builder in this area:**
   - Fact: Measuring | mandelbrot at 2000×2000, checks off (2026-12-15, bc535ee9): Nikaia speed.nika counts 81.9 instructions and 0.076 mispredicted branches a pixel, Rust entry 4 counts 82.0 and 0.080, md5 `520440dc03a35e6a4905061229e99a45`, measured with `nikaia run benches/game/game.nika -- mandelbrot` (45 s).
   - Fact: Measuring | A `simd::Fixed` mask has no `bits()` (ADR-377 D5); pack pixel bits with `for k in 0..<8 { if v.lane(k) <= 4.0 { b = b | (128 as u8 >> k) } }`, which cost nothing measurable against Rust (2026-12-15, bc535ee9).
