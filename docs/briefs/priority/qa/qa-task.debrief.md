1. **Most turns and time:** nothing was costly. The run took about 5 tool calls. The only real step was finding which embedded program in the failing test still used `len()` on text.

2. **Lookups the brief could have handed me:**
   - The failure was a single test in the log, and the input listed it plainly.
   - I had to open the test to find that its embedded program string held the `sha.len()` calls.
   - The brief could have said that the sweep commit `Write the views for len() on text …` misses Nikaia source inside string literals.

3. **Checks:**
   - I ran `nikaia test --filter a_kept_text_parameter` (2 passed), `commit.nika --dry-run` and `commit.nika`.
   - I did not run `pre-push.nika`, `nikaia fmt` or the `expectations` step. A `.nika` test source changed, but no compiler source or output did.
   - Nothing I ran was wasted.
   - I did not check the binary against HEAD before testing. The test passed, so the binary was at least new enough.

4. **One change:** `nikaia fix`, or the NK1383 sweep, should also scan `.nika` text inside string literals in `tests/compiler/tests`. The sweep missed those, and the test run found them one at a time.

5. **The issue and the input:**
   - `complete`. The input named the failing test and showed the warning.
   - The report asks for a `Fixes:` field, but no issue is attached to a QA run. That is fine.

6. **Traps:**
   - Fact: Core | A test whose embedded program is a string literal holds Nikaia source that the NK1383 sweep and `nikaia fix` do not rewrite. Grep `tests/compiler/tests/*.nika` for `\.len()` inside strings after any warning-to-sweep change.
   - Fact: Core | A new warning (NK1383) shows up in a test's stdout as `warning[…]` lines when the test runs a child program. The fix is in the child source, not in the `.stdout` file.

7. **Topic section:** none. I worked outside the topic sections.
   - Fact: none
