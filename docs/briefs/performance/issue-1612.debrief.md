1. **What cost the most:** the two full harness runs (about 2 minutes each) and the slow `nikaia build` of the scratch project. I spent few turns; nothing went in circles.
2. **What I looked up:**
   - #1611's text (the table's columns, the method): it wasn't in my prompt, so I used `benches/yaml/bench.nika` as the pattern.
   - The game's build flags and licence link, from its program page.
   - ADR-377 §4, which leaves float lanes undecided.
   - That `--cpu` takes only `x86-64` levels, not `ivybridge`.
3. **Checks:**
   - Run: `check`, `fmt --check`, the harness (twice), pre-push, and the `simd` probe.
   - Wasted: my first harness run. It printed the ratio ×100 and the wrong version line, so it had to run again.
   - Wasted: a stray `cargo build` inside `benches/game` left a `target/` that I had to delete.
4. **Change that would have saved the most:** inline the parent issue (#1611) whenever the brief says "build its frame together". Its table and columns were the main thing I had to guess.
5. **What the issue lacked:**
   - `broke I3`: #1611 (method, columns, rules for findings) was not inlined. It holds the frame the work depends on.
   - `wrong`: the issue names `game.sh`, but `CLAUDE.md` (*Helper tools*) wants Nikaia. The supervisor's note corrected it.
   - `rules-gap`: the issue doesn't say whether the Nikaia side should also be built at the Rust entry's `target-cpu`. Nikaia's `--cpu` can't name `ivybridge`.
6. **Traps for the next builder:**

Fact: Core | `nikaia build --cpu` takes only `x86-64`, `x86-64-v2`, `-v3`, `-v4` or `native`; to match a Rust entry built for `target-cpu=ivybridge`, use `x86-64-v3`, the least level that holds it.
Fact: Core | `std::simd` has only integer lanes (ADR-377 D1, floats left open in §4), so `simd::Fixed[f64, N]` is refused; float-heavy benchmarks can't match hand-written AVX Rust.
Fact: Core | Running `cargo build` inside a bench crate that is its own workspace leaves a `target/` in that directory; pass `CARGO_TARGET_DIR` under the repository's `target/`.
