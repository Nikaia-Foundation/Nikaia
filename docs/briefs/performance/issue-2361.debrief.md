1. **Most cost:** almost nothing. The run took six tool calls. The only real step was finding that the rule already stood in `docs/measuring.md` and in `benches/game/game.nika`'s `nikaia_env`, but not in the facts that go into a builder's prompt.
2. **Looked up:** where the io-blocking rule lived (`docs/measuring.md`, the `game.nika` comment), the `Paths:` line of the Measuring section in `docs/builder-facts-lookup.md`, and the work dir path (`target/game-bench`). The issue could have named `docs/measuring.md` as the place the rule already stood.
3. **Checks:** `scripts/pre-push.nika` on the staged doc and the `commit.nika` dry run; both were needed. I ran no build or tests, correctly for a docs-only change, so nothing was wasted.
4. **Change that would save the most:** improvement-lane briefs for a Friction point could say "first grep `docs/` for the fact. If it is there, the fix is to move it into an injected facts section."
5. **What the issue lacked:**
   - `rules-gap`: a Friction-filed issue does not say whether its fact is already written down somewhere a builder never sees (here `docs/measuring.md`).
   - `knowledge: Measuring | docs/measuring.md is not put into builder prompts, so a measuring rule a builder must follow belongs in the lookup's Measuring section too.`
6. **Facts:**
   - `Fact: Measuring | A Nikaia program that reads standard input hangs silently under callgrind unless NIKAIA_RUNTIME_CONFIG names a file holding io-method = "blocking" (target/game-bench/io-blocking.toml for a game-bench binary), and only timeout -s KILL ends the hang.`
   - `Fact: none` beyond that one, since this run added it to the lookup.
