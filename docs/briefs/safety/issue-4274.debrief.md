1. **Most cost:** very little. It took about 6 turns to read the brief and ADR-process-command-v1, then to search `docs/supervisor.md` and the lane briefs for a reserved NK block and find none. The blocking point was that the issue needs new codes and names no reserved block.
2. **Looked up:** whether any NK block is reserved for this issue. The brief could have named one or said that none exists. I also read the ADR in full to count the build-time refusals: stream into itself (D2), `within` on a spawned command (D3), and probably the old `process::run`/`spawn` names (D6).
3. **Checks run:** grep of `docs/supervisor.md` for a reservation (useful) and grep of the lane briefs for one (wasted: it returned 100 KB of unrelated report text). A disk check at the end. No builds or probes, as the blocked rule says.
4. **Change that would have saved the most:** the driver should not queue a brief whose issue says "a code from the supervisor's block" until that block is named in the brief. A `Codes: NKxxxx-NKyyyy` line in the brief template would do it.
5. **Issue judged:**
   - `rules-gap`: no rule in `docs/issues.md` asks an issue that adds a build-time refusal to name its reserved NK codes. My report put this under `broke I9`, which is likely wrong: I did not read `docs/issues.md`, and I9 is the rule about steps that need GitHub.
   - `rules-gap`: the issue has no probe of today's `process::run` behaviour. Nothing to run before the first edit is a gap of its own.
   - `knowledge: Core | std::process lives in crates/nikaia-std/src/process.rs and std.contracts, and the env merge is already in runtime/env.nika` (the issue states this, and it is correct).
6. Fact: Core | An issue that asks for a refusal "with a code from the supervisor's block" has none reserved unless the brief names one; that stops the run at once (issue-1318), so check for the block before reading anything else.
7. Fact: none (this run reached no build or measurement in the std/contracts area).
