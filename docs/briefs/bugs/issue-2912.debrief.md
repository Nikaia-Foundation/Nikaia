1. **Cost:** almost none. The run took about 15 turns. The most time went to finding a binary from before the fix: `target/bins/704df2425e7d` predates 023c40061 by commit history, but it already gives NK1125. So I had to try a second one, `4ea77b78f1b4`, which gives NK1245.
2. **Looked up:** the Part I 2.3 rule "A `?.` guards its own member and no more" (`a?.b.c` is NK1125). With it, the issue's expected `2`/`own1` would have read as wrong from the start. I also had to find the fixing commit, which landed under #2911, a sibling issue filed from the same run.
3. **Checks:** the probe (`ref String?` and `String?`, both `.len()` and `?.len()`), `check` on three bins, the new test on the new binary and on the pre-fix binary, `pre-push`, and the commit dry run. The only wasted one was the probe on `704df`.
4. **Change:** a fact that driver bins named by a sha may be built from a dirty tree, so to find a binary from before a fix you should take one at least a commit or two older, and confirm the old output before trusting it.
5. **Issue:**
   - `wrong I5`: the expected result `2`/`own1` for `label?.bytes.len()` contradicts Part I 2.3; only `label?.bytes?.len()` has a type.
   - `rules-gap`: the Found did not name its sibling Found #2911, filed from the same run, whose fix covered this one.
6. **Traps:**
   - Fact: Core | A `target/bins/<sha>/nikaia` may be built from that sha plus uncommitted work, so for a fails-before run check that the old binary really gives the old output, and take an older sha if it does not.
   - Fact: Probes | `a?.b.c` is NK1125 by Part I 2.3, so a Found that expects a value from a `.` after a `?.` member is by design for that shape; probe `a?.b?.c` instead.
7. Fact: none
