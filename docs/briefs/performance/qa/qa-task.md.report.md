Result: done
Files: packages/logic/nikaia.proofs
Commit: packages/logic: drop a proofs-book trace that no question asks, so a cold --locked build accepts the ledger
Body: the driver's "ledgers: regenerate" (7e4965699f) added one trace line (2S]_...) to nikaia.proofs that logic's own cold --locked build refuses ("holds entries no question asked"); three cold builds and two full --refresh runs write the file without it.
Tests: scripts/ledgers.nika -- --check green (32 directories current) with target/bins/7e4965699f02/nikaia; --refresh from HEAD and from the corrected tree both write the committed file
Gate: green
Deviation: the work gate was not run (the driver runs it after a green check)
Found: `ledgers.nika -- --refresh` does not always write the same packages/logic/nikaia.proofs: the driver's refresh of the tree of fe3edb616f added `trace 2S]_?m@I@[qN4m#@=N*0g45aSg{/?DTV3I*Cga[B`, which `nikaia build --locked` in a cold copy of packages/logic refuses with "it holds entries no question asked" (two reruns of `--refresh` on the same sources did not add it; an earlier refresh of this lane wrote a file lacking an entry at src/sv_cnf.nika:151, ab8c350d4a); expected: every refresh writes a file the package's own cold --locked build accepts (ADR-270 D19, D22); suspected: a dependent's build (logic-sound, competition, rod) writes the trace of its own walk into logic's book (proofs_book_render, project_write_union), depending on thread timing; settle by comparing packages/logic/nikaia.proofs after each build of the logic chain.
Needs: none
Changelog: none
Issue: complete
Friction: the driver's refresh follows this commit again (its inputs changed) and may add the line again until the Found is fixed
Disk freed: none
Reviewed: f66574072c68538d89c71e67a4c56d1f25c918a4fc648148b971b5dc179040c2
Pushed: local 4c070900a0de562619437c1fdd02c068b23d18ab
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
