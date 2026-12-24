Result: done
Files: tests/compiler/tests/drive_cleanup.nika tests/compiler/tests/perfgate_trust.nika
Commit: tests: drive_cleanup and perfgate_trust print a failed run's standard error
Body: both were red once in the short checks at 8c3c9193 (every `nikaia run` of a script in them exited 101, stderr dropped). Neither failure reproduces; the next one will say why.
Changelog: none
Pushed: local 24e9c06e80db425465748d85e670ecde3248ba76
Tests: both pass alone and from a copied compiler; the driver's whole filter batch at 8c3c9193 passed 539 of 539 with the two prints in
Gate: green
Deviation: no cause found and no defect fixed: the red did not reproduce, so no unpushed commit is blamed; fmt's rewrapping of older lines in the two files left out
Found: none
Needs: none
Issue: complete
Friction: drive_cleanup and perfgate_trust dropped the child's standard error, so suite.log held only `exit 101` and the cause of the 04:46 red cannot be told
Reviewed: 5cc1a6ea102b4efab11a3dca9ea8dfd8c21d3c2b5ab938b6a31ddf5a0434d707
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
