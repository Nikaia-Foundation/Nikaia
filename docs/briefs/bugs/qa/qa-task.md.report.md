Result: done
Files: docs/specification/adr/README.md
Commit: adr index: one row for prover-method-facts-v1, the merge of develop kept both sides' rows
Body: The merge fa1b3902 kept the lane's row and develop's moved row of ADR-prover-method-facts-v1; the lane's stray row is removed, so the index equals develop's there.
Pushed: local b5c7bad17857f7ea1bf19e35b32af386b3a14d55
Tests: check-adr-refs green; pre-push green with the file staged; warnings.nika on the lane's changed .nika exit 0 (its driver log had no verdict line)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (test cache 5.8G, 12G free)
Reviewed: cf9d39efc3a8475530c291e6ea8f2bce180367fdd30c4b8df0ae55d981db60f6
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
