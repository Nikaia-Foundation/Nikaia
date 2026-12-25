1. **Cost:** the scratch release build and first count took 5 m 42 s, and the probes and rebuilds up to 8 more minutes. The most turns went on finding which tools scan `benches/`, since a frozen `.nika` copy would have turned the warnings census red.
2. **Looked up:** what `check --bounds` reads (strace), who scans `benches/`, how perfgate parses its baseline, and what `scripts/tokens.nika` counts.
3. **Checks:** perfgate on real rows, `--digests`, the perfgate and `drive_perf_lines` tests, warnings, fmt and pre-push. One empty `true` call was wasted. I changed the red rule after the scratch probes and did not rerun them; their printed figures give the same verdicts, and the stand-in test covers the new rule. I counted `check.drive` only unmodified, never with the grown `std`.
4. **One change:** have the brief say that `check` reads `std` only through `std.contracts`, and name the tools that scan `benches/`.
5. **Issue lacked:**
   - `rules-gap`: it did not say what holds when `std` shrinks (the rate rises with no slower checker), or that cheap ledger tokens hide a slowdown.
   - `broke I11`: it did not name the scanners of `benches/*.nika` that a frozen copy must not trip.
   - `knowledge: Measuring | nikaia check on a single file reads std only through the ledger embedded in the binary, never std's sources.`
6. **Traps:**
   - `Fact: Tests and the gate | A .nika file added under benches/ is read by the fmt, warnings, corpus and two it guard tests; a frozen input takes another extension, which nikaia check accepts.`
   - `Fact: Scripts | On 2026-12-22 warnings.nika counted 0 NK1350 in scripts/drive.nika against 40 in docs/warnings.baseline; I left the census alone and did not put this in the report.`
7. **Same area:**
   - `Fact: Measuring | Key files are scripts/perfgate.nika, benches/perf.baseline and benches/compile/*.frozen; measure with nikaia run scripts/perfgate.nika -- --only check.gate,check.chain.`
   - `Fact: Measuring | callgrind-x86_64, 2026-12-22, compiler of 95c726f1b: check.gate 1,027,503,164 over 28,158 tokens, check.chain 505,427,861 over 25,520, check.drive 33,151,053,508 over 79,009.`
   - `Fact: Measuring | 720 unused ledger tokens cost check.gate about 0.7 % and lower its per-token rate by about 2.5 % (scratch build of 95c726f1b, 2026-12-22).`
   - `Fact: Measuring | The aarch64 compile rows got token counts without a new ARM count (3098605994, 2026-12-22); CI's ARM run is their first check.`
