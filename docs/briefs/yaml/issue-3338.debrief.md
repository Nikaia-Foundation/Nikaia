1. **Most cost:** very little. It was one probe and the report, about 6 turns. The most thought went into deciding whether a supervisor comment that says "needs #3632 and #3633, queued before the rerun" counts as a dependency. builder.md lists keywords such as `Needs #N` and `waits for #N`, and this phrasing only roughly matched them.
2. **Looked up:** nothing beyond the inlined issue and comments. I wrote the standalone probe from the 2026-12-12 run comment rather than from the issue body. The body's probe is only a fragment of `packages/yaml/src/main.nika`.
3. **Checks run:** the binary-freshness `git log` (useful), one `nikaia run` of the `ref` probe (useful: it showed NK1343 still happens at HEAD), and the disk figures. None were wasted.
4. **One change:** the driver should treat a supervisor comment that names an open issue as "queued before the rerun" as a `Needs`, or the supervisor should write `Needs #N` into the body when it makes that decision. Then this run would never have started.
5. **Issue judgement:**
   - broke I8: the dependency on "A let mut local holding a lent view … reaches rustc" (#3632) and "An if-expression joining an f-string and a lent view … reaches rustc" (#3633) is only in comment prose, with no `Needs #N` line in the body.
   - broke I3: the body's probe is a fragment of the yaml package, not a runnable snippet. The runnable one is only in a later run comment.
   - wrong I7: "Where" says the NK1102 check "has not been located" and guesses a cause. The 2026-12-06 comment shows NK1102 was right (the body keeps `s`), so the issue's framing ("one of the two is wrong, accept without ref") is outdated, and the body was never updated.
6. **Traps:**
   - Fact: Core | A dependency the supervisor states in a comment ("queued before the rerun of this issue") does not stop the driver from queuing the issue, so check comments for open `#N` before anything else.
   - Fact: Core | The report template's `Fixes: none` is refused by the commit rules, so leave the line out on a blocked run (I wrote it anyway; harmless with no commit, but wrong form).
7. **Work area:**
   - Fact: Views and text tiers | At 6c18b9736 (2026-12-12), `let mut full = s` (with `s: ref String`) followed by `return full.strip_prefix("!!")` passes the checker with NK1261 warnings, then fails in rustc (NK1343 "cannot return value referencing local variable `full`").
   - Fact: Views and text tiers | NK1261 comes from `types_text_by_ref` in `crates/nikaia-std/src/compiler/types.nika` (around lines 742-790). The decided fix is to keep it silent where `ref` changes the inferred keep, comparing `nikaia check --tethers` of both forms.
