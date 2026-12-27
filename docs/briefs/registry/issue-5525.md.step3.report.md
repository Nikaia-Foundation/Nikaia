Result: partial
Files: tests/compiler/tests/registry_workflows_match.nika tests/compiler/tests/registry_workflows_match.stdout tools/registry/nikaia.contracts tools/registry/nikaia.derived tools/registry/nikaia.lock tools/registry/src/main.nika tools/registry/src/workflows.nika tools/registry/workflows/README.md tools/registry/workflows/check.yml tools/registry/workflows/merge.yml tools/registry/workflows/reviewers.toml 
Commit: The registry's merge workflow reads the reviews, and the index names its reviewers
Body: `decide` hands every page of a pull request's reviews and its head commit to `registry check`; `merge` takes that one commit, so a push in between is not merged. No review starts a run, since that run would be of the pull request's own workflow: the daily run or one by hand picks an approval up. `reviewers.toml` with an empty list is the template for the index's root, and `registry workflows` compares its form, not its names. The README says how a reviewer accepts. Both workflows build the toolchain of a98be2f8.
Part: #5525
Changelog: The index's merge workflow accepts an approving review; `registry workflows` also checks that the index has a `reviewers.toml` that is a list of accounts.
Gate: green
Reviewed: 827aeb8fdc7b24f61772d61cdc266fce927a8aed044ef4df7a3564654892f228
Pushed: local dc5c6ec6b3fdd5d01de623a76449a89837fcdf17
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
