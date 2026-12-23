1. **Most turns:** few were lost. The issue's snippet didn't compile as written. It lacks `use std::collections` and `fn main() throws`, so my first probe ended in type errors. Separately, `scripts/probe.nika --file` refused a path under `/tmp`, so I ran `nikaia run` by hand. Running the probe on two older saved compilers took a few minutes.
2. **Looked up:** nothing in the ADRs. I found the naming style of the tests (`ls tests/compiler/tests`) and the saved binaries under `target/bins/`.
3. **Checks:** the probe on HEAD and on two older binaries, `nikaia lower` to read the generated call, the new test with `--both-settings`, `fmt` on a scratch copy, pre-push, and the commit dry run. None were wasted, but the older-binary runs proved little. Both already passed, and I never checked that those commits come after 4ad6aa9bf. So my report's "fixed between 4ad6aa9bf and d15624003" is a guess, not a measurement.
4. **One change:** have `agent.nika` run the issue's probe on `$NIKAIA_OLD` before the brief goes out, and put the output in the brief. An already-fixed issue then shows on the first line, and the run is just "add the test, commit".
5. **What the issue lacked:**
   - `wrong I5`: the snippet does not compile as written (no `use std::collections`, no `fn main() throws`), so its "Today: NK1343" can't be reproduced as given.
   - `broke I5`: it doesn't say which binary produced the NK1343 output.
   - `knowledge: Core | an issue written about 1,800 commits before its run may already be fixed; run its probe on HEAD before planning.`
6. Traps for the next builder:
   - `Fact: Core | scripts/probe.nika --file refuses a path outside the working directory; copy the probe under target/ or run target/fast/nikaia run FILE from the scratch directory.`
   - `Fact: Core | a regression test for a bug that is already fixed can't be shown failing when every saved binary in target/bins/ already passes it; say so under Tests:, and run git log on each binary's commit before you name a range for the fix.`
7. No topic section was named or used.
   - `Fact: none`
