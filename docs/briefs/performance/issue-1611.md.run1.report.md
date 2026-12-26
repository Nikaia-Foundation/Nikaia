Result: partial: mandelbrot is not in the table (its sub-issue #1616 is open), and no issue number is known here for the causes of the n-body, spectral-norm, fannkuch-redux, fasta, k-nucleotide, reverse-complement and json losses
Files: benches/game/README.md README.md website/research/performance/index.md
Commit: benches/game/README.md: the method and the table of every Benchmarks Game problem against its fastest Rust entry, linked from README.md and the performance page
Body: Frame items 1-3 were built by the children (game.nika, not game.sh, by CLAUDE.md's helper-tools rule). This run adds item 4, benches/game/README.md, with the programs, the method, the table of a full `nikaia run benches/game/game.nika` today (7 problems and json, every output the same byte for byte) and the known cause of each loss, rows where Nikaia loses kept. It also adds item 5, a link from README.md (Very fast) and from website/research/performance. Two earlier commits made game.nika run again: json/input.nika used chars(), now an error, and k-nucleotide/main.nika's sort key was a view, now NK1104. Figures moved since the children: fasta plain 3.66x -> 3.08x, speed 0.96x -> 0.78x; k-nucleotide plain 8.08x -> 6.37x; reverse-complement plain 23.2x -> 20.9x; json 1.33/1.65/1.93x.
Part: #1611
Tests: nikaia run benches/game/game.nika (all problems, exit 0, outputs the same byte for byte); json/input.nika fails on HEAD's version with the chars() error and runs after the fix; nikaia check of every main/speed.nika; pre-push green with the docs staged (page-examples green)
Gate: green
Deviation: item 1 is benches/game/game.nika, not game.sh (CLAUDE.md, helper tools are Nikaia); item 2's token column holds Nikaia and Rust only, as game.nika prints it
Found: none
Changelog: benches/game/README.md: the Benchmarks Game table. Seven programs of the Computer Language Benchmarks Game and the json package, each counted with callgrind against the fastest Rust entry published there, with the method and the known cause of every loss; linked from README.md and the performance page.
Issue: broke I4: Done when asks for every sub-issue's program, but mandelbrot (#1616) is a separate open sub-issue and this frame names no Needs #1616; broke I7: Done when asks every losing row to have an issue naming its cause, but those issues were filed by the driver from the children's Found lines and their numbers reach no builder, so the frame cannot check it
Comment: #1611 benches/game/README.md now holds the method and today's full table (Nikaia 0.0.1431). Left: mandelbrot (#1616), and links from the README's causes to the performance issues filed from the children's Found lines (n-body has no attributed cause yet; spectral-norm signed /2 and scalar divide; fannkuch-redux and reverse-complement run-time pshufb, ADR-377 section 4; k-nucleotide keyed hash; json path text and per-character copy). Their numbers are not visible to a builder.
Owner: none
Friction: game.nika prints its table only at the end, so the first full run (9 minutes) lost every row when k-nucleotide failed to build; one problem's failure could leave the rows counted so far
Disk freed: target/game-bench 530M removed; target/nikaia-project-tests 856M, 13G free, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 0e1eecdbace272ca86733e1dfed2ddc6a2fab91f1883d446fb8cff308665e7a3
Pushed: local 5ee574af16e94531dbaceb0938771d58d3b5e5c5
Needs: none
Supervisor: 2026-12-15: mandelbrot (#1616) is built (bc535ee9, on queue/performance); #1611 goes again for its rest: a cause issue for every row where Nikaia counts more.
