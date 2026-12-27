1. **Cost:** pre-push's expectations check (about 15 minutes) ran twice; the first run was red on tests my selection had missed. I also stopped one build cycle to change `WALK_VERSION` from 58.0 to 59.0, and lost a round to a kept walk that made the fix look dead.
2. **Lookups the brief could have given:** that `WALK_VERSION` keys the kept walks, that `develop` already held 58.1, and where claims are proposed (`bounds_derived.nika`) and proved (`bounds_walk.nika`).
3. **Checks:** issue probes, `lower-std` fixpoint, fmt, clippy, warnings, 362 `.bounds` tests, 106 tests with an inner `--bounds`/`--asserts` program, 73 `it` bounds tests, pre-push twice. Wasted: the first pre-push and the probes before the version raise. The package `nikaia.proofs` ledgers were not checked.
4. **One change:** builder.md should say that a prover change raises `WALK_VERSION` above `origin/develop`'s before the first build, and that both groups of bounds tests run before pre-push.
5. **Issue:**
   - `wrong I7`: lending alone did not lose the facts; the causes were a cast around the index and a cut as the argument.
   - `knowledge: Ledger and bounds proofs | A derived claim is only a proposal, proved at every call, so proposing more cannot make the prover unsound.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | check --bounds returns a kept walk from ~/.cache/nikaia/walks until WALK_VERSION is raised, so an unchanged probe hides a prover fix.`
   - `Fact: Ledger and bounds proofs | A test about an open goal can become proved when the prover improves; change its inner program so the goal is open again, do not only bless it.`
   - `Fact: Core | nikaia fmt on a test not yet in today's format rewrites the whole file, so do not format a test whose .nika you did not edit.`
   - `Fact: Core | The cycle's grep '^error' misses rustc errors under --message-format short, because those lines start with the path.`
7. **Same area:**
   - `Fact: Ledger and bounds proofs | Key files: bounds_derived.nika (proposes claims), bounds_walk.nika (bounding_derived_side and bounding_derived_each prove them at calls), bounds_proven.nika (WALK_VERSION, 59.0 at e4a42125, 2026-12-26).`
   - `Fact: Ledger and bounds proofs | Measure with nikaia check --bounds FILE, and --bounds-trace LINE for the facts of one goal; the new test went from 1 to 4 of 5 indexes proved (e4a42125, 2026-12-26).`
   - `Fact: Ledger and bounds proofs | Field rules (items[..] < value.len()) seem to be found only where a method of the type itself reads self.value[..] by an element (probe at e4a42125, 2026-12-26; cause suspected, not traced).`
