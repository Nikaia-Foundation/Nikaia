1. **Most costly:** tracing the cause. The issue's suspicion pointed at `keeps` running before the tiers. Disproving it took several rounds of probe variants and contract reads before `--tethers` and `nikaia.contracts` showed `keep s` was the problem. Waiting on the build cycle and the tests (about 15 minutes) was the biggest block of wall time.
2. **Looked up:** how `keeps.nika`'s `through_a_view` and `reached_of` relate to the tether pass's `lends_in_own`. I also had to find that a method-call view (`s.trim()`) is never followed in `keeps`. That an existing `keeps_a_text_parameter` already used the name only showed up as an NK1148 refusal at `lower-std`.
3. **Checks run:** probes on `$NIKAIA_OLD`, the known test before and after, two `lower-std` runs plus the build, `nikaia test --filter` with four filters, clippy and pre-push. Wasted: the non-text twin probe (`ref Item`), which stops at NK1104 for an unrelated reason, and one `lower-std` round lost to the name clash.
4. **Builder.md change:** add "a keeps defect: compare the callee's `nikaia.contracts` `keeps`/`signature` line and `check --tethers` against the method-call twin first". That would have settled the cause in two calls.
5. **Issue:**
   - `wrong I7: keeps did keep s; the keep itself was the defect`.
   - `broke I5: the Found named only the ?? shape; the plain call, field assign and struct-wrap shapes failed too`.
6. **Traps:**
   - `Fact: Lowering and lower-std | keeps.nika already has keeps_a_text_parameter(expr, …); grep a helper's name before adding one, or lower-std refuses with NK1148 and costs a round.`
   - `Fact: Core | commit.nika refuses a report path outside the checkout with a bare "Error: Outside(...)"; keep step reports in docs/briefs/.`
7. **Topic facts:**
   - `Fact: Ledger and bounds proofs | A function's keeps are shown in the probe's nikaia.contracts (signature "(keep s: String, …)") and its lending in check --tethers; a kept text parameter is lowered by value, a lent one as &'a str tied to where its view goes (2026-12-13, 820c0242).`
   - `Fact: Ledger and bounds proofs | keeps.nika follows views through own calls (through_a_view) but not through method calls, so a call-versus-method twin is the quickest check of a keeps defect (2026-12-13, 820c0242).`
