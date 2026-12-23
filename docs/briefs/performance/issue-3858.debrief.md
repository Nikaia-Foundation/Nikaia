1. **Most turns or time:** two things. The first was building per-instruction attribution: callgrind's `--dump-instr` file format, and `mawk` lacking `strtonum`, took about 4 turns. The second was the one full `game.nika` run, about 15 minutes. The cause itself was found quickly.
2. **What I had to look up:**
   - That the bench-history tables live on the `origin/bench-history` branch (`history.tsv`).
   - The rules in ADR-377 D10 for proving a lookup's index.
   - `lanes_at_most` in `check_simd.nika`.
   - `game.nika`'s build settings: manifest, `--cpu`, `RUSTFLAGS`.
3. **Checks:** callgrind (plain and `--dump-instr`) on the old program, two variants and Rust #6; `nikaia check`; `pre-push`; one `game.nika -- fannkuch-redux`. None were wasted. Plain callgrind showed only `main`, so `--dump-instr` was needed anyway.
4. **One change:** a facts line saying to read `history.tsv` on `origin/bench-history` before believing a ratio, and that Rust #6's count varies with rayon's scheduling. That would have settled To build 1 at once.
5. **What the issue lacked:**
   - `wrong I7`: "1.13× … so it grew". `history.tsv` shows speed-unsafe at 334.6M from its first row. The 1.13× divided by Rust #6's 2026-11-23 count of 81.5 a permutation; Rust #6 has counted 75.2 since 2026-12-06.
   - `broke I7`: the place it named for the win (compiler, lowering, std) was not marked as a hypothesis, and the cost was the program's own.
   - `knowledge: Measuring | Rust #6 (rayon) counts 75.2 Ir a permutation on CI but 81.5 on a 4-core builder machine, so a local ratio differs from the page's.`
6. Traps for the next builder:

Fact: Measuring | A ratio quoted in an issue is checked against `git show origin/bench-history:history.tsv` (one row a day per program) before bisecting: a moved denominator looks like a regression.
Fact: Measuring | Per-instruction counts need `valgrind --tool=callgrind --dump-instr=yes`; the file's positions are `instr line`, so the cost is the third field, and `awk` here is mawk, with no `strtonum`.
Fact: Measuring | A `lookup` index masked with `& simd::splat(15)` costs a `vpand` per call; a `let` list of constant `Fixed::from([...])` vectors is proved by ADR-377 D10 and needs no mask.

7. Work area: Benchmarks Game performance (new section).

Fact: Benchmarks Game | `nikaia run benches/game/game.nika -- fannkuch-redux` with `NIKAIA=target/fast/nikaia` takes about 15 minutes. 2026-12-15, 0.0.1771, commit 90191a513: speed-unsafe 76.0 Ir a permutation (275.8M at n 10, 2124 tokens), 0.93× Rust #6 at its local 81.5; speed 104.4, 0.48× Rust #4.
Fact: Benchmarks Game | A single program is counted by copying it into a project with `game.nika`'s `nikaia.toml` (opt-level 3, codegen-units 1), building with `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3`, and running callgrind with `NIKAIA_RUNTIME_CONFIG` set to a file holding `io-method = "blocking"`.
