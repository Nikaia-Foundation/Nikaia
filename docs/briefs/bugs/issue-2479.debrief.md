1. **Most cost:** the issue's probe. It was written on one line (`{ let mut g = String()  g.push_str(text) ... }`), which Nikaia refuses. I needed one turn to see that and rewrite it over several lines. Then I tried to bisect the fix with the stored binaries, but every one of them already passed.
2. **Lookups:** I checked whether `tests/compiler/nikaia.derived` needs a record for a new test (it doesn't, only the library files), and what the commit range of the #2425 run was. A brief that said "probe passes at HEAD, write the pin test" would have saved both.
3. **Checks:** I ran the probe on the 4 stored binaries, the new test with `--both-settings`, pre-push, and the commit dry run. The bisect loop over binaries was wasted, since all of them passed and none was older than 11-28.
4. **One change:** builder.md should say how far back `target/bins` goes and what to do when the fix is older than every kept binary: name the range and stop, with no bisect.
5. **What the issue lacked:**
   - `rules-gap: the Found's probe was flattened onto one line, which Nikaia refuses (statements need newlines); no rule asks a Found's snippet to be runnable as written.`
   - `rules-gap: I13 asks for the fixing commit, but builders cannot bisect a fix older than the kept target/bins binaries without a second target/.`
   - `knowledge: Probes | the date the Found was written (the #2425 run's D32 commit, 4cd478955) was what bounded the fix range.`
6. **Traps:**
   - `Fact: Probes | A Found's one-line snippet joins statements with two spaces; Nikaia needs newlines between statements, so re-wrap it before reading a parse error as the defect.`
   - `Fact: Core | target/bins keeps only the last few driver binaries (here 4, all from 11-28); a fix older than them is named as a commit range under Deviation, not bisected.`
   - `Fact: Core | tests/compiler/nikaia.derived records only the library sources, so a new test program needs no entry there.`
7. `Fact: none`
