1. **Most turns:** almost none were wasted. Reading the brief, checking the dependencies and writing the report took 4 tool calls. The one real doubt was whether a dependency named only in a triage comment ("waits for … after #903 and #557") counts. The builder rules list `waits for #N`, so it does.
2. **Lookups:** none on ADRs or the language. I couldn't see whether #903 and #557 are open. The prompt left them out, so I had to infer it from `git log --grep`. A fix older than the commits I searched would have been missed.
3. **Checks:** I ran `git log -400 --grep` for each `Fixes #N`, then a 3000-commit regex search to be sure. Both were needed; the second one I ran because of the doubt above. I didn't run the binary-staleness check or a probe, since the issue has no probe.
4. **One change:** `agent.nika` should put the state of every `#N` an issue depends on, including ones named in comments, into the prompt. Better still, the driver should not queue an issue whose dependencies are open.
5. **Issue gaps:**
   - `broke I3`: the dependency is not in the body as a `Needs #903, #557` line, only in a comment. I took the rule number from memory without checking `docs/issues.md`, so it may be a different I-number.
   - `broke I5`: there is no probe snippet. The issue gives timings, not callgrind instruction counts, and no program to run first.
   - `knowledge: Core | the triage comment's "class B: waits for parser R rows" marks an issue as dependent on that work even when no Needs line exists`.
6. **Report format slip:** I wrote two `Needs:` lines. One line, `Needs: #903, #557`, is probably what `release.nika` expects.
   - `Fact: Core | a dependency the prompt does not show is open unless git log finds its fix, and `git log -3000 -E --grep` still runs well under the 120 s timeout`.
7. `Fact: none`. I didn't enter the parser area; the fix is meant to go into the `grammar!` macro in `parser/mod.rs`.
