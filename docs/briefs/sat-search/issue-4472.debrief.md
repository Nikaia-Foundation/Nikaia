1. **Most cost:** deciding whether this was a defect at all. The issue reached me on the bug template, but its Found is a research question ("no figure yet on whether a walk would help"). I spent a few turns reading `docs/issues.md` I5, I6 and I8 and `docs/solver-research.md` before I could settle on closing it as by design. That took about 12 turns, which is cheap.
2. **Looked up:** that `rephase` leaves the walk out on purpose (its doc comment, from eacf3a6f9), the test that pins the O I B F B cycle, and how a by-design close with no commit should be reported. The brief could have named `rephase`'s doc comment and the earlier commit's subject.
3. **Checks run:** the binary-staleness check, the one `nikaia test --filter "rephasing cycles"` in `packages/logic` (passed), and the disk figures. None was wasted. I ran no build, `lower-std` or pre-push, because nothing changed.
4. **Change that would save the most:** the driver should file a Found that asks "would X help" as a feature or research issue with a measurement Done when, not on the bug template with "reproduce and fix".
5. **What the issue lacked:**
   - broke I5: its probe (the `rephases N` count) has no expected against actual output, because no defect exists.
   - broke I8: no Done when fits a feature. It should say what walk to build and which `compare --sat` figure decides it.
   - rules-gap: no rule sends a research-question Found to a feature or research issue instead of the bug template.
   - knowledge: Core | A design choice in `packages/logic` is recorded in the function's doc comment and in `docs/solver-research.md`, not in an ADR, so a by-design close there cites the function and the commit.
6. Fact: Core | When a Found is a question rather than a wrong output, close it as by design, citing the function's doc comment and the commit that chose the behaviour; there is nothing to reproduce.
7. **Next builder in this area:**
   - Fact: SAT search | The rephase cycle is `rephase` in `packages/logic/src/sv_sat.nika` (O I B F B, every 1000*(n+1) conflicts at stable restarts), pinned by the test "rephasing cycles original, inverted, best, flipped, best", which passed 2026-12-21 at 2b6a279df.
   - Fact: SAT search | The figure a walk would be measured against is 8183e862 in `docs/solver-research.md`: 24 of the 128-file SAT Competition 2025 sample solved, PAR-2 100.9 s (measured 2026-12-21).
