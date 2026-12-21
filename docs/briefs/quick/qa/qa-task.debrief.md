1. **Most time:** the two builds and perfgate runs, though they were cheap. Working out that nothing relevant had changed since the baseline took the most thinking. Total was about 8 tool calls.
2. **Lookups the brief could have handed me:**
   - The input path was wrong: the brief says `quick/qa-input.txt` while the Facts say `priority/qa/`. I used the `quick` one.
   - Which perfgate binary and tree the driver measures.
   - Which files `check.gate` depends on, so I could rule commits out without diffing.
3. **Checks:**
   - Run: `perfgate --only check.gate` on the existing binary, then on a HEAD build.
   - Skipped: clippy, `pre-push` and tests, since nothing was committed.
   - Wasted: the HEAD rebuild added little, because `check` never reads the emitter.
4. **One change:** have the driver say in `qa-input.txt` which binary (the sha) produced a red `PERF` line, and whether it was re-measured. A one-line "re-run the failing perf row first; if green, report a flake" rule in `qa.md` would have cut the work to two calls.
5. **Issue gaps:** `rules-gap`. The red step is a perf gate, and no rule asks the input for the binary's sha or a second measurement.
6. **Trap:** `Fact: Core | A red PERF row in qa-input may be a transient: re-run \`nikaia run scripts/perfgate.nika -- --only ROW\` on the current binary before hunting a cause (2026-12-21, check.gate 1082942065 red, then 1029676009 green).`
7. **Topic section:** I did not name or work in one.
   - `Fact: none`
