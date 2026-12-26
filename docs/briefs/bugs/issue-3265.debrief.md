1. **Most turns:** almost nothing; the whole run took 7 tool calls. The one slip: I put an `ls` of a missing brief in the same command as the probe, so the probe showed exit 2. For a moment the passing probe looked like a failure.
2. **Looked up:** only the fixing commit. `git log --grep` on `3254` found it, and it also showed that #3273 is the same defect. The brief could have said that #3273, a sibling Found of the same run, was already closed by then.
3. **Checks run:** the probe with both inputs (`"abc"` and `""`), the commit search, and one `nikaia test --filter` of the existing pinning test. None was wasted, though once the test proved to hold the issue's exact probe, the hand-run `""` case added nothing.
4. **One change:** the driver should check whether another issue from the same run's Found lines was closed by a commit whose message quotes the same function (`precondition_call`), and skip or close the duplicate before it starts a builder.
5. **What the issue lacked:**
   - `rules-gap`: no rule makes the driver drop duplicate Found lines from one run before filing them. #3265 and #3273 are the same defect, filed twice.
   - `broke I13`: the issue was queued after its fix had landed under another number. The issue says nothing about that, though it does ask the builder to check.
6. Fact: Core | Never put another command after a probe in the same tool call: its exit code hides the probe's, so a probe that passed reads as a failure.
   Fact: Probes | Before building, `git log -400 --oneline --grep=<function the Found traces>` often finds a fix that landed under a sibling issue's number filed from the same run.
7. Fact: none
