1. **Cost:** the first full `game.nika` run (about 4 min). It stopped on fannkuch-redux speed's wrong output, so the whole table had to run again after the fix (another 8.5 min). Installing cargo-audit took 3.5 min.
2. **Looked up:**
   - cargo-audit was not installed, and `-n` without a fetched database printed nothing.
   - The range_spelling guard rejects an inclusive `for` head, so `0..k` has to be written `0..<k + 1`.
   - The Benchmarks Game's ranking page and its entry pages; #6 links fxhash, which is unmaintained.
3. **Checks:**
   - Useful: `cargo tree -i`, `cargo audit` on a scratch crate for entry #6, the fannkuch speed program run on its own before and after the fix, `pre-push` with the pages staged.
   - Partly wasted: the separate k-nucleotide and json run, since the full rerun repeated it.
4. **Change that would have saved most:** a measurement brief should first run each speed program alone (a few seconds) to check its output, before the full table.
5. **What the issue lacked:**
   - `knowledge: Measuring | cargo-audit is not installed; install it with cargo install --locked cargo-audit, and a run with -n only works once the advisory database has been fetched.`
   - `rules-gap: the issue did not say that #6, the next-fastest entry, links fxhash (RUSTSEC-2025-0057), so the fallback search had to be done again.`
   - Otherwise complete.
6. **Traps:**
   - `Fact: Scripts | The range_spelling guard rejects any inclusive for head (for i in 0..k), so an inclusive loop is written 0..<k + 1; a mechanical rewrite to 0..<k changes what the program does (fannkuch speed.nika, b866987fc).`
   - `Fact: Measuring | No test runs benches/game programs, so a regression shows only as a FAIL "prints another output" line from game.nika; run the failing binary under target/game-bench/bin by hand.`
7. **Benchmarks Game work area:**
   - `Fact: Benchmarks Game | Measure with NIKAIA=$NIKAIA_OLD $NIKAIA_OLD run benches/game/game.nika (all problems, 8.5 min, 2026-11-23); the work dir target/game-bench takes about 600 MB.`
   - `Fact: Benchmarks Game | On 2026-11-23 at 898eb049 (Nikaia 0.0.1557), k-nucleotide counts 2.85x / 0.97x against Rust #3, json 1.20x / 0.89x / 0.83x serde_json, fannkuch-redux 6.74x / 1.37x.`
   - `Fact: Benchmarks Game | The k-nucleotide Rust #3 row's checks-off instructions vary between runs (307.3 and 304.7 on 2026-11-23), because threads and the per-process hash seed change them.`
