1. **Cost:** three compiler defects (NK1343) blocked the walk change before it could build: map hashers in 75c9cabd and 35d3ce802f, a pushed element in d867fe95. Each took its own fix, test and 4-12 min build cycle. My first version of the third fix also lowered wrongly and had to be redone.
2. **Looked up:** how a `WALK_VERSION` raise treats the committed proof books (from earlier commits and `scripts/ledgers.nika`), where the counters are written, and whether `Quot` truncates.
3. **Checks:** lower-std fixpoint, clippy, fmt, pre-push, `tests/compiler` filters, `it` prove/bounds, logic's tests, `ledgers --check`, callgrind. Wasted: one measurement called with a wrong script path, one taken before the books were refreshed, and a second lowering cycle for one fmt line I should have checked before the first.
4. **One change:** builder.md should say that a raised `WALK_VERSION` means `ledgers.nika -- --refresh` before any before/after figure and before the commit.
5. **Issue:**
   - `broke I9`: item 4's counter in `NIKAIA_PROVER_COUNTS` needs new Rust, which the issue forbids.
   - `broke I5`: the 179,880 baseline names no command or commit; I measured 187,818.
   - `rules-gap`: its file list left out `bounds_rules.nika`, `bounds_proven.nika` and `bounds.rs`, which the changed type of `ask` touches.
   - `knowledge: Ledger and bounds proofs | The walk's ask closures returned a bool, so the solver's values did not reach bounds_walk.nika before #4929.`
6. **Traps:**
   - `Fact: Core | nikaia test run inside packages/logic can rewrite its committed nikaia.lock (it added register-hint on 2026-12-24), so check git status before committing.`
   - `Fact: Core | Run nikaia fmt on changed .nika files before the lowering cycle, since a later format fix changes the lowered digest and costs another cycle.`
7. **Next builder:**
   - `Fact: Ledger and bounds proofs | Refuting values live in BoundsWalk.refuting, tried in bounding_put and filled by bounding_refuting_kept (bounds_walk.nika); NIKAIA_BOUNDS_COUNT=1 prints walk.refuted, walk.ends and walk.ask (b8f52942, 2026-12-24).`
   - `Fact: Ledger and bounds proofs | check --bounds src/sv_simplex.nika in packages/logic with NIKAIA_WORK_LOG and a fresh cache: 187,818 questions before, 151,747 after b8f52942 (2026-12-24).`
   - `Fact: Ledger and bounds proofs | check --bounds scripts/gate.nika under callgrind, blocking io-method: 1,196,141,832 Ir before, 1,129,006,075 after b8f52942 (2026-12-24).`
   - `Fact: Ledger and bounds proofs | The try with each name's bounds (walk.ends) helped only 6 times against 136,915 walk.refuted on packages/logic, so nearly all the gain comes from the solver's own values (b8f52942, 2026-12-24).`
