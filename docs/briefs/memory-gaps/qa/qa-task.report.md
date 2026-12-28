Result: done
Tests: Two full `ledgers.nika --refresh` runs on a scratch export of HEAD: the first added the missing trace line, the second (line committed) changed nothing. `pre-push.nika` on the staged file was green, including `solver_` and `prover_`. The whole short check and `ledgers.nika --check` were not rerun. Fix committed locally as 3e5bbd87f1, not pushed.
Gate: green
Deviation: none
Found: The driver's ledger refresh of 2026-12-27 22:10 (commit ffbf8c92d1) removed "trace fg+l4daSqItBnPp*G`m`0PtXy-a`WV7tk:h:LZ8A" from packages/logic/nikaia.proofs, though builds and full refreshes of the same sources write it; not reproduced, cause unknown.
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: Ruling out why the 22:10 refresh dropped the line took two full ledger refreshes and several package builds, and still did not explain it.
Pushed: local 3e5bbd87f1b6d06c3b595b822c9f90ba2aa447b3
Commit: logic's book holds again the trace a ledger refresh dropped
Files: packages/logic/nikaia.proofs

> The red check is fixed by local commit `3e5bbd87f1`, "logic's book holds again the trace a ledger refresh dropped". It isn't pushed.
> 
> **Cause:** the driver's own commit `ffbf8c92d1`, "ledgers: regenerate for the tree under test", deleted one `trace` line from `packages/logic/nikaia.proofs`. The check's builds wrote the line back, so the check ended with a modified file. All its test steps had been green.
> 
> **Fix:** I put the line back. The file is now identical to the version before that commit (`d852d501`) and to what the check itself produced.
> 
> **How I checked it:**
> - A full `ledgers.nika --refresh` of the old HEAD adds the line.
> - A second full refresh with the line committed changes no files, so the driver's next refresh should leave it alone.
> - `pre-push.nika` was green on the staged file, including the `solver_` and `prover_` tests.
> - I didn't rerun the whole short check or `ledgers.nika --check`; the driver runs its checks again.
> 
> **Still open:** I don't know why the 22:10 refresh dropped the line. I couldn't reproduce it with either the normal compiler or the one that refresh built. If a later ledger commit deletes a `trace` line from that file and the check turns red the same way, the refresh isn't deterministic, and that would need its own issue.
