1. **Most cost:** finding which commit fixed it. The probe passed at once, but no kept binary is older than 13a7f74c2, so I couldn't bisect. Reading commit messages left a suspected fix (a54a33658), not a proven one.
2. **Looked up:** whether an existing test already pins this shape (two greps), and the cause in a54a33658's message and diff. The brief could have named the #2425 run's commits ("Part of #2425"), whose messages describe this exact rustc error.
3. **Checks:** probe and struct variant on `$NIKAIA_OLD` and on the two older kept binaries, then `lower` to read `__nikaia_main`, the new test with `--both-settings`, and pre-push. The two older binaries only proved "fixed before 13a7f74c2", which a54a33658's date already suggested, so they were mostly wasted.
4. **One change:** say in builder.md what to do for fails-before when the probe already passes and no older binary is kept. Either accept "not shown, suspected fix named", or say where older binaries live.
5. **What the issue lacked:**
   - `wrong I5`: the expected output `def` for `out[1]` is false. `out` is `[abc, x, def, y]`, so `out[1]` is `x`.
   - `broke I7`: the cause was unmarked, though the same run's own commit a54a33658 had already traced it (rebind of `words` in `check_core_a_binding_naming`) and fixed it. The Found was filed after the fix landed.
   - `knowledge: Probes | target/bins/ keeps only the last few HEAD binaries, so a fix older than them cannot be bisected without building an old commit.`
6. Fact: Probes | A Found filed from a run that also committed fixes may already be fixed by that run's own commits: `git log -400 --grep='#<source issue>'` first, and read their messages for the Found's rustc error.
   Fact: Probes | `target/bins/<sha>/nikaia` holds only the driver's last few HEAD binaries (3 on 2026-11-28, oldest 13a7f74c2), so a fails-before run for an older fix is not possible without a second target.
7. Fact: none
