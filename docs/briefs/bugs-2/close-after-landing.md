Close with a comment once the lane's commits are on develop (nothing to build):
- #4030: uncached lower-std of a `git archive ff6fd94f76` copy by its own binary (fresh cache, salt) writes the committed files, no diff. Guard: `gate_fixpoint` in scripts/gate.nika (driver, --all).
- #4352: `ledgers --check` green at ff6fd94f76: the committed packages/logic/nikaia.proofs is what a build writes. Guard: that check (CI and driver).
- #4751: fixed by 5cfff685fc (red lane, on develop); check with scripts/warnings.nika, close with a comment
