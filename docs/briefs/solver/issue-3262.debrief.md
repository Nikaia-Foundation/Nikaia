1. **Most cost:** re-proving cycles (about 10–25 min each, five in all) and `--bounds-trace` on `sv_simplex.nika` (about 10 min, since it checks the whole package). Each new cause showed up only after a full cycle. The session interruption and the `fmt` detour (HEAD's files are not in `fmt`'s style) cost more on top.
2. **Looked up:** ADR-prover-found-facts-v1 D3/D4/D8/D9/D11. I also had to find where the found result relations live (`bounding_returns`, `bounding_found_path`), the measured claims of #3366 in `derived_claims`, and `rules_candidates`/`rules_outside`'s bare-field drop. A pointer to `bounds_rules.nika` `rules_candidates` and `bounds_derived.nika` `derived_claims` would have saved about 15 turns.
3. **Checks:** scratch `check --bounds` probes were cheap and decisive. Env-gated `eprintln!` in the lowered `bounds_rules.rs` was decisive, but cost a build each. Wasted: the first real-file trace run alongside `lower-std` (it doubled the time), and the first debug run that watched `cols` instead of `ks`. The full `ledgers --check` was redundant, since the driver refreshes them.
4. **Change:** builder.md should say: before any walk change, instrument `rules_candidates` (what each candidate is dropped by) on the real file, with a one-build debug recipe. Rules are dropped silently there; the trace shows `rules: none` and no reason.
5. **What the issue lacked:**
   - `broke I7`: the cause is "unknown", with no suspected file or settling check. There were five causes: D8 for a struct parameter, D11 literal claims, `insert` steps, untyped `for`/`let` bindings dropping fields by name, and D3 for the `pub` type.
   - `knowledge: Prover | a type's rule is dropped without a word when any body changes a field of that name through a value whose type rules_typed does not know (rules_outside's bare-field fallback)`.
   - `knowledge: Prover | --bounds-trace prints "lost rule ... line N" for intermediate rounds; only the goal's "rules:" line tells whether the rule held in the end`.
6. **Traps:**
   - `Fact: Prover | check_visit_stmt leaves format-string holes out, so a walk built on it (rules_escapes did) misses a value handed on inside f"{...}"`.
   - `Fact: Core | HEAD's bounds_*.nika and sv_simplex.nika are not in nikaia fmt's style, so carry your hunks over with diff -u of fmt(HEAD) against fmt(yours), patched onto HEAD's text`.
   - `Fact: Probes | a .bounds probe whose main calls the tested fn inside an f-string hole made main a builder and gave false rules until 105a136b; bind the call to a let first`.
7. **Next builder in this area:**
   - `Fact: Ledger and bounds proofs | check --bounds --bounds-trace sv_simplex.nika:564 packages/logic/src/sv_simplex.nika takes about 10 min (2026-12-14, 105a136b) and shows "lost rule SvBigRow: length cols ks, line 578" though sv_big_reduced's claim is proved at line 618`.
   - `Fact: Ledger and bounds proofs | sv_simplex.nika: 436 indexes, 188 proved after 105a136b (186 before, 7fc03ccab), check --bounds on the file`.
   - `Fact: Ledger and bounds proofs | packages/logic's GCD test (sv_simplex.nika:4055) overflows its stack on HEAD 7fc03ccab`.
