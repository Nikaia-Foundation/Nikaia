1. **Most cost:** very little. The run was about 10 turns. The most time went into deciding whether the open text positions work (#743) still blocked this issue, because the last driver comment says "waits for #743" and the supervisor comment says "unblocked".
2. **Looked up:** whether `Pos.forward(bytes:)` exists (it doesn't, NK1171), and which existing tests already cover `before`/`after`/`between`. The brief could have said that the probe passes since commits 71a74e37 and 56232d4a.
3. **Checks run:** the issue's probe, a probe of `forward`, the new test with `--both-settings`, pre-push, and the commit dry run. None were wasted. I did no build because there was no compiler change.
4. **One change:** when a supervisor "unblocked" comment names the commits that built the fix, the brief should say "probe likely passes; pin it". That turns the run into a test-only run from the first turn.
5. **What the issue lacked:**
   - `wrong I7`: the cause "not built, std text methods" was really ADR-374 D1-D3 as a whole, which was built under #743.
   - `broke I13`: the yaml D8 cuts are given as the motivation but are not a To build item or in Done when.
   - `rules-gap`: no rule asks the driver to retract its "waits for #743" comment after the supervisor unblocks the issue. The contradicting comments cost the dependency check.
6. **Facts:**
   - `Fact: Core | When an issue's comments both say "waits for #N" and "Unblocked (supervisor)", the later supervisor comment counts, and the run goes on if the probe passes.`
   - `Fact: Probes | ADR-374 D4 Pos.forward(bytes:) is not built yet (NK1171), so code that steps through bytes can't cut at text positions until #743 builds it.`
