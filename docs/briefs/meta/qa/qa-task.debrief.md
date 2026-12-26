1. **Time:** `warnings.nika` (about 4 min, run twice) and two `pre-push` runs (about 8 min each with `lower-std` or the warnings step) cost the most; `walk-version` forced a second lowering cycle.
2. **Looked up:** that `origin/develop` had already fixed the line (7539dea30f), what `walk-version` asks, and that std tests run as `nikaia test --std --filter NAME`.
3. **Checks:** `lower-std`, build, `pre-push`, the filtered test and clippy were useful. The second `warnings.nika` run was wasted, because I had cut the first one's verdict off with `tail`; my first test command also used a positional filter, which the rules already forbid.
4. **One change:** have the driver's `qa-input.txt` say whether each red line's file already differs on the fetched `origin/develop`, and name the commit.
5. **What the brief lacked:**
   - `rules-gap`: that `develop` already held the fix.
   - `rules-gap`: what to do when a short-check red comes from `develop` but `develop` has since mended it; the "report `blocked`" rule names only the check for the mark, and I fixed it in the lane with identical lines.
6. Fact: Core | Before fixing a red step, run `git fetch origin develop && git diff HEAD origin/develop -- FILE`; if `develop` mended it, copy its exact lines so the merge takes them as one (52e59fb9, 2026-12-26).
   Fact: Scripts | `pre-push`'s `walk-version` is red on any edit to a walk file, even inside a `test` block, until `WALK_VERSION` in `bounds_proven.nika` is raised.
   Fact: Scripts | `scripts/warnings.nika` prints its `warnings green` or `red` verdict above a long list of lowered counts, so `grep` for it instead of using `tail`.
7. Fact: none
