1. **Most time:** waiting on builds. There were three `lower-std` and build cycles of 3–10 minutes each, because a `bounds_*.nika` change makes std re-prove. One old-binary `lower-std` round was lost to NK1245: a `match` handing back a tuple with view parts (`(String, String, Vec[Expr])`).
2. **Looked up:** where derived claims are proposed, asked and stated (`derived_claims` and `derived_candidate`; `bounding_derived_asked`, `bounding_derived_side` and `bounding_derived_entry`); how D1 names an element (`element_name`, giving `xs[v]`, or `bounding_read`, giving `xs[][t]`); and that `parse_i64` is `text::parse_i64`. The brief could have named these 6 functions.
3. **Checks run:** the issue probe on the old and new binaries; the old-vs-new `check --bounds` diff over the 103 derived tests (cheap and decisive); the fixpoint build; fmt; clippy; pre-push; the dry run. None were wasted. The fixpoint build cost about 10 minutes and changed nothing, as expected.
4. **One change:** for claim and walk work, builder.md could say to iterate with `$NIKAIA_OLD lower-std` alone until it refuses nothing, before the first build. I did this, but only after one refusal.
5. **What the issue lacked:**
   - `knowledge: Prover | a derived claim's candidates come only from the callee's body, so a claim whose constant lives in the caller's guard (D7) needs a scan of the callers' comparisons, paired with each call by argument position.`
   - Otherwise `complete`: the ADR comment and the probe were enough.
6. **Traps:**
   - `Fact: Lowering and lower-std | a `match` whose arms hand back a tuple that holds a `ref` part (`(name, "", args)` with `args: ref Vec[Expr]`) is NK1245; call a helper inside each arm instead.`
   - `Fact: Prover | a test that puts a method and a free function under the same name trips the derived gate "a name defined more than once in the file", and no claim is derived for either.`
7. **Work area:**
   - `Fact: Prover | derived element-read claims (ADR-prover-array-terms-v1 D7): `derived_guards` and `derived_read_claims` in bounds_derived.nika, `bounding_derived_read` in bounds_walk.nika; most_read_claims() = 4 (2026-12-07, 5a07dffc).`
   - `Fact: Prover | an old-vs-new `check --bounds` diff over the 103 tests/compiler tests with derived rows (each copied alone into the scratchpad) takes about 2 minutes and shows every verdict change (2026-12-07, 5a07dffc: only the new test changed).`
   - `Fact: Prover | `$NIKAIA_OLD lower-std` after a change to bounds_derived.nika or bounds_walk.nika took 2m50–3m22 per run (2026-12-07, base 5cda19f37).`
