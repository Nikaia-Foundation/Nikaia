1. **What cost the most:** not much. Three tool calls and the report took about four turns in all. The real cost was the driver queueing #727 at all, since its own last comment says that everything left needs a decision.
2. **What I looked up:** whether the work was still open (`git log --grep='#727'`, which found nothing), the figure in `benches/lowering/README.md`, and whether any ADR decides mimalloc, `lg_verify` or the interner (none does). The brief could have stated "remaining items need decisions; no ADR yet" up front.
3. **Checks:** I ran the git log, read the bench README and grepped the ADRs; none of it was wasted. I did not check whether `target/fast/nikaia` was older than HEAD and did not run a fresh `lower.sh count`. The 3,097 M figure I reported is a month old (2026-10-20), not measured today.
4. **The change that would save most:** the driver (or `builder.md`) should not queue an issue whose latest comment says "needs a decision" until a newer ADR or comment records one. Today a builder run is spent rediscovering that.
5. **What the issue lacked:**
   - `broke I6`: the remaining items are marked as needing a decision, yet the issue is labelled `ready`, not `decision`. I took the rule number from the run rules in my prompt and did not open `docs/issues.md` to confirm it, so the citation is unverified.
   - `rules-gap`: the issue never states the original goal in instructions. It gives 58.6 s of CPU, the comment gives Ir, and the bench counts a different input (`source.nika`), not the tools package.
   - `broke I5`: no fresh reference figure on HEAD; the 3,097 M dates from 2026-10-20.
6. **Traps for the next builder:**
   - `Fact: Core | Before building a long-running performance issue, read its latest comment: an owner or builder note that "what is left needs a decision" means Result: blocked at once, unless a newer ADR records the decision.`
   - `Fact: Measuring | benches/lowering/lower.sh count measures benches/lowering/source.nika (the former converter, about 5,000 lines), not the tools package, and its README table holds the last recorded Ir figure.`
