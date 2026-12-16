1. **Most time:** the bounds report runs on the logic package, about 1.5 minutes each, three times. The first run was wasted: my grep filtered for `sv_sat.nika:525`, but the report prints the file once as a header and then bare line numbers. After that, trying to name the fixing commit without a binary from before the fix.
2. **Looked up:** how to call the bounds report (`check --bounds`, `--bounds-trace LINE`). I also had to find out that `nikaia test --bless` writes a `.bounds` file only when an empty one already exists.
3. **Checks:** the bounds report on `sv_sat.nika` (needed, two runs useful, one wasted by the grep), the trace (it settled the cause), the probe run and its bounds report, the test blessed twice (the first bless wrote no `.bounds`), pre-push, the commit dry run twice (I reworded a `Fixes #3259` in the body).
4. **Biggest saving:** the brief template for a bounds `Found:` should give the command as run (`cd packages/logic && nikaia check --bounds [--bounds-trace N] src/F.nika`) and say that rows are keyed by line number under a `--- file` header.
5. **What the issue lacked:**
   - `broke I13`: the Found was filed from a binary older than the tip. The fix for #3259 landed a day later and already proved the site.
   - `broke I5`: the Found gave the trace but not the command that produced it.
   - `knowledge: Probes | target/bins holds only the last few shas, so a fails-before for a fix older than a day cannot be run without building it`.
6. Traps the next builder will meet:
   - `Fact: Core | a new program test pins its bounds report only once an empty NAME.bounds exists before 'nikaia test --bless'; bless never creates one.`
   - `Fact: Probes | a 'check --bounds' report prints '--- FILE' and then rows keyed by bare line numbers, so grep a site as '^ +LINE ', not 'FILE:LINE'.`
7. Facts for the bounds work area:
   - `Fact: Ledger and bounds proofs | 'cd packages/logic && nikaia check --bounds src/sv_sat.nika' covers the whole package in 1m33s (2026-12-07, ff3a66a0c); sv_sat: 159 indexes, 93 proved; 132 operations, 82 proved.`
   - `Fact: Ledger and bounds proofs | '--bounds-trace N' lists the facts asked per goal and the count "connected of held"; a goal whose own-length fact is missing from that list was crowded out by the cap (bounding_nearest).`
