**(1) Cost:** waiting on the lower, build, lower cycle (run twice, because I found the unproved-index cause only after starting the first) and then on clippy and the tests.

**(2) Looked up:** that `bt_may_not_run` is D2's rule and `comptime_culprit` names the callee for NK1152, and that `check_core_comptime.nika` had the new NK2605 helper in front of both. Neither the QA input nor the builder report said which earlier refusal NK2605 now hides.

**(3) Checks:** the three `it` modules, three `--filter` runs, `unproved --check`, clippy and pre-push were all useful. The first clippy run was wasted: its `head` cut off the result, so I ran it again for the exit code.

**(4) Change:** a builder that adds or moves a refusal ahead of an existing one should run the `it` modules that assert the old code (`grep -rln NKnnnn crates/nikaia/tests/it/`) and `unproved.nika -- --check`. Either would have prevented this QA run.

**(5) Issue:**
- `knowledge: Core | A new early refusal that sets "already said" suppresses later ones (NK1152), so grep the Rust tests for the codes it can now hide.`

**(6)**
- `Fact: Core | scripts/unproved.nika -- --check is red when a new .nika line indexes with [0] inside a closure despite a len() check; read it with .get(0) ?? return.`
- `Fact: Core | A run_in_background command's output file stays empty while its greps match nothing, so a wait loop must test for an expected line, not for any output.`

**(7)** `Fact: none`
