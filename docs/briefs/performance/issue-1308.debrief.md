1. **Most cost:** very little. It took four tool calls. The only time went to deciding whether ADR-100 D7 (from #1984) counts as closing #1913. It decides the per-function entry but not the on-disk store, so I treated #1913 as still open.
2. **Looked up:** whether #1912 and #1913 are open. The prompt did not give their state, so I ran `git log --grep='Fixes #N'` on each. I also read the ADR-100 D7 text to see how much of #1913 it answers.
3. **Checks:** the dependency greps (needed), the ADR diff (needed) and the disk figures (required). None were wasted. I ran no probe because the issue has none, and I did no build. I never opened `docs/issues.md`: I took I11 from the subject of commit fa1101e9 and I2 from the earlier run's comment, so those two judgements are unverified.
4. **One change:** the driver should not start a builder on an issue whose last driver comment says it waits for issues that are still open (#1912, #1913). If it does start one, the prompt should give those issues' state.
5. **Issue judgement:**
   - `broke I2`: item 1 refers to "the per-file key issue split from #1277" instead of naming #1912.
   - `broke I2`: the issue body has no `Needs #1912` / `Needs #1913` line; the dependencies appear only in comments.
   - `broke I11`: the 11.0 s figure names no commit, and *To build* leaves out the panics pass (28.6 s, the largest cost).
   - `rules-gap`: no rule asks that, when an ADR partly answers an issue's dependency (D7 for #1913), the issue says what is still open.
6. `Fact: Core | ADR-100 D7 (owner, 2026-11-17) decides the per-function contract entry but not the on-disk form of the store, so #1308 still waits for #1913 until that form is decided.`
