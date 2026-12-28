Result: done
Tests: `adr_refs` and `adr_rename` with `--both-settings` passed, and each failed against HEAD's old scripts in a `git archive` copy; `nikaia run scripts/check-adr-refs.nika` passed with the `oracle/crate` link in place (25625 citations checked)
Gate: green
Deviation: `scripts/adr-rename.nika` had the same walk and was fixed in the same commit (`9fad86364b`, local, not pushed); the later short checks were not rerun, since the driver runs every step and reported only this one
Found: a link inside the root that points to its own parent makes the walks of `check-adr-refs.nika` and `adr-rename.nika` recurse until they fail (seen with the old `check-adr-refs.nika`, `ln -s .. tree/packages/out`): `Error: packages/out/packages/out/…: Too many levels of symbolic links (os error 40)`
Needs: none
Changelog: The ADR citation check and the ADR rename tool no longer stop at a link that leads out of the root or nowhere.
Issue: none
Owner: none
Comment: #5746, then `compare.sh` leaves the ignored link `packages/parser-generator/oracle/crate` pointing into `/tmp`, which turned `check-adr-refs.nika` red until `9fad86364b`
Friction: none
Pushed: local 9fad86364ba02e82657851e52db65656179eb4bf
Commit: check-adr-refs, adr-rename: a link that leads out of the root, or nowhere, is passed over
Files: scripts/adr-rename.nika scripts/check-adr-refs.nika tests/compiler/tests/adr_refs.nika tests/compiler/tests/adr_rename.nika

> The citation check that turned the short checks red passes again, fixed in commit `9fad86364b` (local, not pushed).
> 
> **Cause.** This was not a citation problem. `packages/parser-generator/compare.sh`, run while moving the winnow-grammar pin (#5746), leaves a git-ignored link, `oracle/crate`, pointing into `/tmp/wg-check`. `scripts/check-adr-refs.nika` walked into it, and `fs::metadata` stopped the whole check with `the name leaves the root it was given`. None of the unpushed commits changed the script, so any checkout where `compare.sh` had run would fail this way.
> 
> **Fix.** The check now passes over a link that leads out of the root or nowhere; other errors are still thrown. `scripts/adr-rename.nika` had the same walk, so I fixed it too.
> 
> **Checked.**
> - `check-adr-refs.nika` passes here with the link still in place (25625 citations).
> - `adr_refs` and `adr_rename` now create both kinds of link. They pass under both settings and fail against the old scripts.
> - In pre-push, fmt, ADR citations, version and warnings are green.
> - The driver runs every step even after a red one, and this was the only one it reported. I did not rerun the others.
> 
> **Also broken, not fixed.** A link *inside* the root that points to one of its own parent directories still makes both walks recurse until they fail:
> 
> ```sh
> mkdir -p tree/packages && ln -s .. tree/packages/out
> nikaia run check.nika -- --root tree     # check.nika: a copy of check-adr-refs.nika
> # Error: packages/out/packages/out/…: Too many levels of symbolic links (os error 40)
> ```
> 
> No such link is involved in this failure.
