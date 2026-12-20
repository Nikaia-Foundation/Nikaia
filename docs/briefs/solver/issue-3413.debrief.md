1. **Most cost:** two `lower-std` → build cycles, each one re-proving std after a `bounds_walk.nika` edit (about 3–10 minutes each). The first was wasted on an NK1197 (`c <= 1 << 30` needs parentheses), which old-binary `lower-std` reported only after the full run. The second was needed because the `ref mut self` receiver showed up only after the first build.
2. **Looked up:** ADR D8 and D15 text, and D15's commit (32ec7a334) and D11's (199ae97af) to see how a scaled end was built. Also how found relations flow through `BoundsReturns`: rounds, `ReturnsWalked` cache, `BoundsJoined`, two consumers. One map of these five places would have saved about 10 turns.
3. **Checks:** issue probe plus 6 variants on the old binary (most useful: `return v`, `ref self`, a direct `self.assign(k << 1)` call), the new test, 19 related `.bounds` tests, the `ledgers.nika --check` run, clippy, and `pre-push`. Wasted: the first cycle (above). The 19 bounds tests and clippy all passed and found nothing, but they were cheap insurance.
4. **One change:** builder.md should say: "before the first `lower-std` on a `bounds_*.nika` edit, run `$NIKAIA_OLD check` on a scratch copy holding the new functions, to catch NK1197/NK1105 in seconds". Also: "probe the issue's shape with each receiver form (`ref self`, `ref mut self`) and with each operator replaced by its linear twin (`<<` → `*`)".
5. **Issue judged:**
   - `wrong I7`: the Found traced only `within`'s coefficient 1. `v << 1` was also no linear term (no Shl arm in `bounding_lin`), and a `ref mut self` callee gets no field relation.
   - `broke I5`: the probe was prose fragments, not a whole file.
   - `knowledge: Prover | a method taking ref mut self gets no found relation to a self field's length (BoundsReturns.within needs !taken.is_mut).`
6. Fact lines:
   - `Fact: Prover | x << k became a term of the walk only with #3413 (bounding_doubled); before that a shift had only a range, so a relation through it was never found.`
   - `Fact: Prover | a found field relation (within) is refused for any ref mut self method; the scaled relation of #3413 instead asks length_stays(body, "self.f"), which treats every self.m() call as a change.`
   - `Fact: Core | two methods of the same name in two impls of one test file lose D11 ("defined more than once"), so give a second test type distinct method names.`
7. Topic-section facts:
   - `Fact: Ledger and bounds proofs | found relations of a result run through BoundsReturns → bounding_returns_round (walk setup, ReturnsWalked, found) → bounding_return_relations_with → consumers bounding_relations_of and bounding_derived_side, all in bounds_walk.nika; a new relation touches all five plus BoundsJoined.`
   - `Fact: Ledger and bounds proofs | on 2026-12-13, at dac077935, an old-binary lower-std after a bounds_walk.nika edit took 3 min 22 s wall (6 min user) and the 19 .bounds tests about shifts/D8 took about 5 min with --both-settings.`
