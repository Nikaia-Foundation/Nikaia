1. **Most cost:** finding out whether an NK block had been reserved. I grepped `docs/supervisor.md`, the brief and `docs/` for one and found nothing. That took about 3 turns of 7, and the answer was "none".
2. **Looked up:** where reserved NK blocks are recorded. Nothing in the repository says, and I found only earlier reports that say "no NK block was reserved". The brief could have said "no code reserved" or named the code.
3. **Checks run:** the binary-against-HEAD check, the probe under `run`, and the probe under `--check`. All were needed: they show the defect still exists today. The greps for a reserved block were wasted, since a missing code shows from the brief and issue alone.
4. **One change:** the driver should not queue an issue whose decision says "new NK code" until a code is written into it or the brief. Failing that, the brief should carry a line `NK code: NKxxxx` or `NK code: none reserved`.
5. **What the issue lacked:**
   - `broke I9`: the decision comment orders a new NK code but names none, so the issue is `ready` without being buildable.
   - `knowledge: Core | Reserved NK blocks are written nowhere in the repository; a builder learns one only from its brief or issue.`
6. **Facts:**
   - `Fact: Core | An issue whose decision orders "a new NK code from the reserved block" without naming it is blocked at once; check the brief and issue for an NKxxxx before running anything past the probe.`
   - `Fact: Probes | A struct declaring one field twice passes check and fails in rustc as NK1343 "field specified more than once" (4d58a1c2, 2026-12-09); the literal's twin check is NK1172 a_field_written_twice in check_buildtime.nika.`
7. `Fact: none`
