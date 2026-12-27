Result: partial
Files: tools/registry/nikaia.contracts tools/registry/nikaia.derived tools/registry/nikaia.lock tools/registry/nikaia.toml tools/registry/src/check.nika tools/registry/src/main.nika tests/compiler/tests/registry_check_reads_an_approving_review.nika tests/compiler/tests/registry_check_reads_an_approving_review.stdout
Commit: `registry check --reviews`: an approving review of the head commit accepts a change
Body: What a person decides (a new package, a change of owner, a version taken back) is accepted when an account of the index's `reviewers.toml`, read at `--base`, has approved exactly `--head`, is not the author, and no listed account's newest answer asks for changes. A new package and a change of owner then wait their 72 hours; a refusal stays one.
Part: #5525
Changelog: `registry check --reviews FILE --head COMMIT` reads the reviews GitHub lists, so a new package can enter the index once a listed reviewer has approved it.
Gate: green
Reviewed: d0ee446307ae464e5457c5f2f815510822b0d73190e17829398cbe0475615cc4
Pushed: local a98be2f80d23eba4e37c404b7427758f242d8196
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
