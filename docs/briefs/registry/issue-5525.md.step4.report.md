Result: partial
Files: tests/compiler/tests/registry_check_asks_for_review.nika tests/compiler/tests/registry_check_asks_for_review.stdout tests/compiler/tests/registry_check_reads_an_approving_review.stdout tests/compiler/tests/registry_check_signature_verdicts.stdout tools/registry/nikaia.contracts tools/registry/nikaia.derived tools/registry/nikaia.lock tools/registry/src/check.nika tools/registry/src/main.nika
Commit: `registry check` names the owners to be told of a new key or a change of owners
Body: The second line of the output, `owners: ada, grace`, holds the owners as they stand at `--base`, so that a change of owners names those who can object. It is there for `wait` and for a `review` of a change of owners, and leaves out what cannot be a GitHub account's name, since the workflow will write the names with `@`. The workflow follows in its own commit, because it is pinned to this one.
Part: #5525
Changelog: `registry check` prints `owners:` with the accounts to be told where a new key waits or a package's owners are to change.
Gate: green
Reviewed: 5f386191be3419c9f73ac42e3c870c86e7a4366b50cb18087665bc6126938a8d
Pushed: local a491f7c96dd75abeb5db03c23ea408dae5c09077
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
