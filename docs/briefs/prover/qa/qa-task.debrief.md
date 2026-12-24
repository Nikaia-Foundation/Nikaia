1. **Biggest cost:** time went on the `nikaia check` of `packages/logic` with three binaries (about 6–10 min; the b84a53ca93 run hit the 590 s timeout after logging its lines). In turns, it was working out why the gate was red here but green on `develop`.
2. **Looked up:** the per-file figures (`target/drive-work.log`), the baseline rule (more than 25 % and more than 1000), that the baseline header leaves a raise to the red lane, and that the green CI ledgers job on `develop` prints the grown files.
3. **Useful:** `workgate.nika` on the driver's log, the CI ledgers job log, and the three-binary comparison. **Wasted:** reading `aa345fecdb` and searching commit messages for figures; neither settled the cause.
4. **Best change:** have the driver put the full `over` lines and `Work:` line at the top of `qa-input.txt`, with `develop`'s CI figures for the same files.
5. `rules-gap`: the brief's `suite.log` tail cut off the four red files' figures.
5. `rules-gap`: the QA rules say a baseline is raised only by the owner, but `benches/work.baseline`'s header says the red lane decides since 2026-12-23.
5. `knowledge: CI and caches | A green develop CI ledgers job prints the work gate's WORK lines for grown files, which gives the "before" figures without a build.`
6. `Fact: Core | The work gate reads figures summed over every proof pass in target/drive-work.log; suite.log keeps only its tail, so rerun scripts/workgate.nika with --log on that file.`
6. `Fact: Core | A binary from target/bins/<sha> checks a git-archive copy of packages/logic with an empty NIKAIA_CACHE_DIR, so per-pass walks and asks can be compared across commits without building.`
7. `Fact: CI and caches | Work gate asks on packages/logic, unpushed e7c42d88 / develop ce148c95 (CI run 51474057147) / baseline: sv_fast 6646/3977/3984, sv_num 3349/3186/2200, sv_pre 4159/3800/3150, sv_row 4599/4180/3438 (2026-12-24).`
7. `Fact: CI and caches | A cold nikaia check of packages/logic took about 340 s with three such runs in parallel on 4 cores (2026-12-24, e7c42d88 and 666d0827).`
7. `Fact: CI and caches | b84a53ca93 already gives HEAD's sv_fast, sv_num and sv_row asks, so the added work came earlier in origin/develop..b84a53ca93; which commit is unknown (2026-12-24).`
