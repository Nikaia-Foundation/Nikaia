Result: done
Files: tools/registry/src/check.nika tools/registry/src/publish.nika tools/registry/nikaia.contracts tools/registry/nikaia.derived tools/registry/nikaia.lock
Commit: tools/registry: lend the index file and the entry to `index_add`, not a copy
Body: `check.nika` and `publish.nika` cloned an argument `index_add` only borrows; the two NK1350 warnings were above the census and printed into six registry and publish tests' output.
Pushed: local 9985c2f9c3ca0e1ec0f4b19a6ba3506ef26a6520
Tests: the 15 changed tests (publish_, registry_, grammar_members_a_wrong, grammars_of_several) 15 passed; warnings.nika green on both files; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 327bd5adb022bc835bab0cf3777017cc881a3b540c839c318f8e101ed0b4ead9
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
