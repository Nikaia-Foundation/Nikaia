1. **Most time:** getting compiler binaries for old commits. None existed, so I built each one in a profile dir of its own (about 4 minutes each). Two bisect rounds were wasted because the build script copied a stale binary when cargo failed: the pipe into grep hid the exit code.
2. **Looked up:** how the work gate sums its lines (`workgate.nika`). Which builds produce the baseline: the logic build and its rod, from `ledgers.nika`. That the walk count does not depend on the cheap tier (`walk.asks` and `walk.walks` in `bounds_walk.nika`). The settle loop in `contracts/panics.rs`.
3. **Checks:** the HEAD measure of logic alone was wasted, since the rod build also counts. The 691993374 and its-parent measurements were wasted on the stale binary. The 9a3d5de64, c38a3b427 and d63e6bd93 builds failed or were not needed: those commits do not build without `lower-std`. The useful ones: aee878077^, aee878077, 96d83623f, bccc04a3b and 2a0b82eff.
4. **Change that saves most:** keep a binary per commit for `develop`'s last ~30 prover commits (`target/bins`), or give builder.md a sanctioned "build an old commit" recipe. Then an I7 cost check takes minutes, not a bisect setup.
5. **What the issue lacked:**
   - `wrong I7`: it blamed aee878077, but aee878077^ already gives the raised figures.
   - `broke I5`: the before/after pair compares two branches (77840bb8e against 13ecdf6af), not aee878077^ against aee878077.
   - `knowledge: Measuring | the work baseline for packages/logic sums the logic and rod --locked builds, 5 WORK lines per file at HEAD.`

Fact: Core | A commit between the prover lane's "regenerate" commits often does not build alone (its lowered files land later, E0425 in package_plan), so bisect only on "ledgers: regenerate" or "queue: regenerate" commits.
Fact: Measuring | `cargo build ... | grep` hides cargo's failure; check that the binary exists before copying it, or a bisect measures the previous binary.
Fact: Ledger and bounds proofs | A file's work figure is per-pass walks times passes; since d63e6bd93 the D4 settle loop (panics.rs `bounds_package_settle`) proves a woken file whole again, so passes rose from 3 to 5 for packages/logic files.
Fact: Ledger and bounds proofs | Measure: `NIKAIA_WORK_LOG=L NIKAIA_CACHE_DIR=fresh nikaia build --locked` in packages/logic, then in rod, summing walks and asks per file. HEAD 39f8bfba3 (2026-12-21) gives sv_cnf 3100/6077, sv_sat 5201/21761, sv_simplex 15294/38510; 96d83623f gives 1728/3370, 2039/7742, 8436/20809.
Fact: Ledger and bounds proofs | An old commit builds without disturbing target/fast via `git archive REV` and `CARGO_TARGET_DIR=target cargo build --config 'profile.bisect.inherits="release"' --profile bisect -p nikaia`: about 4 minutes and 1.8 GB, delete it after.
