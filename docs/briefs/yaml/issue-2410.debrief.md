1. **Most cost:** working out that this was no defect but an unbuilt ADR. I had to read all of ADR-374 and then check `std.contracts` to see that `find` still returns `i64?` and `text::Pos` does not exist. It took about 8 turns, which is cheap.
2. **Looked up:** that ADR-374 D1/D2/D5 are unbuilt and that #743 is the issue that builds them. I found it in `docs/bootstrap.md` and the roadmap. The issue could have said "waits for #743".
3. **Checks:** the probe (needed), a second probe for `m.start` (needed: it showed `find` still gives a number) and `git log --grep` for #743 (needed). None were wasted. I skipped rebuilding the stale binary, since `std.contracts` already settled it.
4. **Change:** when the driver files a `Found:` whose cause is "not built", it should look for the ADR's build issue and add `Needs #N`. The run would then stop in turn one.
5. **What the issue lacked:**
   - `wrong I7`: the cause "std text methods" is false. D3/D4 sit on D1/D2/D5, none of which is built.
   - `broke I4` (dependency): the issue does not name #743 as what it waits for.
   - `rules-gap`: no rule asks that a Found about an unbuilt part of an accepted ADR be checked against that ADR's build issue before filing.
6. **Traps:**
   - `Fact: Core | ADR-374 (text::Pos, find returning text::Match with start/end, before/after/between, forward/back) is not built until #743 closes: String::find returns i64? and text::Match has no positions, so a probe using them is NK1171/NK1245 by not-built, not a defect.`
   - `Fact: Probes | A Found that says "not built" names an accepted ADR; grep docs/bootstrap.md and docs/project_status_and_roadmap.md for that ADR's build issue before reproducing.`
