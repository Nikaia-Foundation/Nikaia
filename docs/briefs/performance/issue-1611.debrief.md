1. **Most time:** the first full run of `game.nika`, about 9 minutes. k-nucleotide failed to build late in the run, and because the table prints only at the end, every row counted before it was lost.
2. **Looked up:** the per-row causes and figures, gathered from eight child commit messages. Also the issue numbers for those causes, which I never found. I also had to find that `chars()` and the NK1104 lambda-key refusal had changed since the children ran.
3. **Checks run:**
   - Two full `game.nika` runs; the first was wasted.
   - `nikaia check` on every `main`/`speed.nika`; it would have caught the k-nucleotide break before the first run.
   - A fails-before run of `input.nika`; `pre-push`, three times.
   - The build turned out to be a no-op.
4. **One change:** builder.md could say: "Before a long bench harness run, `nikaia check` every program it builds; language refusals land daily."
5. **What the issue lacked:**
   - `broke I4` | *Done when* asks for every sub-issue's program, but it names no `Needs #1616` for mandelbrot, which is open.
   - `broke I7` | *Done when* asks every losing row to have a cause issue, but it gives no list of the cause issues the children filed, so a builder cannot check it.
   - `wrong I1` | item 1 asks for `game.sh`, but the harness is `game.nika`, by CLAUDE.md's rule that helper tools are Nikaia.
   - `rules-gap` | a frame issue whose children finished could carry their figures in one place; they are spread over comments and commit bodies.
6. **Facts for the next builder:**
   - `Fact: Measuring | benches/game/game.nika prints its table only after every problem has run, so check all bench programs with nikaia check first, or one build failure discards the whole run.`
   - `Fact: Measuring | Bench programs under benches/ are not in any test, so a language change such as chars() becoming an error or the NK1104 lambda-key refusal breaks them silently; expect fixes before measuring.`
