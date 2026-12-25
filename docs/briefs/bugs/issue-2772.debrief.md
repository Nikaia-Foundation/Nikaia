1. **Most cost:** finding which commit fixed it. The fix landed under #2674 with no mention of `sort_by_key`, so grepping the log for #2772 or `sort_by_key` found nothing. What found it was the log of `emit_core_args.nika`, the file the issue suspected. Small extra cost: one parse slip in my test, where `{ ... } return v` on one line needs a `;`.
2. **Looked up:** nothing from ADRs or the language. I had to check which old binaries exist in `target/bins/` (only the last three commits), and that none predates the fix.
3. **Checks:** the probe on `$NIKAIA_OLD` and on the two older binaries, `nikaia lower` to see the closure, the test with `--both-settings`, pre-push, and the commit dry run. The runs on the two older binaries were wasted: both passed, which only showed the fix was older than either. I did not run the test against an unfixed compiler, because no binary from before the fix was available.
4. **One change to save the most:** for an issue filed from an earlier run's `Found:`, the driver could list the commits since that run that touched the suspected file. That leads straight to the fix.
5. **What the issue lacked:**
   - `rules-gap`: the issue does not give the date or commit of the binary the Found's probe ran on, so I could not tell whether a fix had landed after it.
   - `knowledge: Probes | when an issue's probe passes on develop, run git log on the file the issue suspects; the fix often lands under another issue's number without naming the shape.`
6. Traps the next builder will meet:
   - `Fact: Core | target/bins/ keeps only the last few HEAD builds, so a fails-before run for a fix older than them needs a build of the fix's parent, or the report says it was not run.`
   - `Fact: Probes | a one-line block followed by another statement needs a ';' (for i in 0..<n { v.push(i) }; return v), or the parser says "Expected }".`
7. `Fact: none`
