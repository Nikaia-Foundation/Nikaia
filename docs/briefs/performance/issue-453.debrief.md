1. **Cost:** almost nothing (6 tool calls). The main cost was reading the issue's long comment thread to work out which steps were already built. The body is still the original question, and the build history is spread over about a dozen comments.
2. **Lookups:** whether any `#453` commits exist (none match `--grep`, since past runs cited commit hashes in comments instead), and the Part I 2.6 line that says there is no `s.len()`. The brief could have listed the steps still open.
3. **Checks:** binary freshness, plus two probes (`s.len()`, `s[1]`). The `s[1]` probe was wasted: NK1245 doesn't tell you whether `s[n]` on text is refused on purpose. `git log --grep` found nothing useful.
4. **One change:** the driver should not start a brief whose issue its own `issue-check` failed (here it moved #453 to `decision` the same day). Failing that, the brief should carry the issue-check result at the top.
5. **Issue:**
   - `broke I8`: there is no *Done when*.
   - `broke I9`: the *To build* list exists only in a 2026-10-05 comment and is half built since.
   - `broke I6`: "a hash a program can call" is open with no decision and no `decision` split.
   - `rules-gap`: a long-running issue has no rule asking for a "remaining items" summary in its body once comments mark steps built.
6. **Facts:**
   - `Fact: Core | An issue whose last comment is the driver's "not queued, its form misses ..." is blocked before reading further: report Result: blocked, Needs: supervisor decision, nothing committed.`
   - `Fact: Checker and views | s.len() on text still compiles (prints the byte count) although Part I 2.6 says there is none; #453 step 7 is unbuilt, so don't read its acceptance as a defect to fix in passing.`
