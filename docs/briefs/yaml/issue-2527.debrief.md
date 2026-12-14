1. **What cost the most.** The bytes variant's total was misleading. In that build `text::find` was not inlined (138 of its 225 instructions a row), so the two loops differed by more than their cuts. Finding that took a callgrind_annotate pass and an extra search-only variant. Before that, it took several turns to work out how release builds are configured (reading `brc.nika`'s `nikaia_toml`) and to find that no committed program held the earlier 142/175 Cursor figure.
2. **What I looked up.** How brc.nika builds and runs a Nikaia program: the `[build]`, `checks` and `[trust]` settings and `user-pool = 1`. ADR-text-positions-v3 D11 (`p.bytes()`), to give the bytes variant the same search. NK1302 forced a bounds guard there. Where `benches/*.nika` files are checked (the corpus test).
3. **Checks run.** The fast build, `nikaia check --sharing --tethers` on the four files, the corpus test and pre-push. The first corpus test run was wasted: it lists files with `git ls-files`, so my untracked files were not in it.
4. **One change that would save the most.** For a measurement issue, the brief should give the release build and run recipe (brc.nika's manifest and runtime config) and say to measure a search-only baseline next to the variants, so that inlining differences show.
5. **What the issue lacked.**
   - `broke I5`: "a Found line where the cut by Pos costs more" names no reference figure or tolerance.
   - `rules-gap`: the earlier 142/175 Cursor measurement has no committed program or input, so it cannot be reproduced.
   - My own input generator is also uncommitted; the README only describes the input's shape.
   - `knowledge: Measuring | a two-variant callgrind A/B of a Nikaia loop needs a third, shared-work-only variant, since LLVM inlines differently in each build.`
6. Facts for the next builder:
   - `Fact: Core | tests that list files with git ls-files (corpus_shares_one_undecided_…) skip untracked new files, so stage them before running the test.`
   - `Fact: Measuring | a Nikaia program counted by hand is built as a project with brc.nika's nikaia_toml settings (opt-level 3, codegen-units 1, its checks and optimization) and run with NIKAIA_RUNTIME_CONFIG naming a file with user-pool = 1.`
7. Facts for the same work area:
   - `Fact: Measuring | benches/brc/cut/{base,find,pos,bytes}.nika and its README hold the text-cut A/B; 2026-12-14 at b74bb3ff8, 100 000 rows of 13 bytes, instructions a row minus base: find 81.0, cut by Pos 86.0, bytes[..].text() 225.0 (138.0 of it in a text::find left out of line).`
