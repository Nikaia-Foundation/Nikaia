1. **Most time:** four `lower-std` and build cycles. A change to a `bounds_*.nika` re-proves std, so each cycle took about 10 minutes. Two of them came from slips a cheaper check would have caught first: the `ref self` call that rustc refused (E0596), and the `WALK_VERSION` raise that pre-push asked for.
2. **Looked up:**
   - The refutation sites: `refuting_values` has about eight callers across `prover_walk.nika` and `prover_state.nika`.
   - That the loop invariant lives only in `LoopRecord` and is read by `through_loops`.
   - The `WALK_VERSION` rule in `bounds_proven.nika`.
   - That `probe.nika` refuses files outside the checkout.
3. **Checks:**
   - Useful: the probe matrix on the old binary (it found the compiler panic), the known test, `nikaia test --known`, pre-push with expectations and walk-version, clippy, the fixpoint.
   - Partly wasted: the first build, lost to E0596, and one extra cycle only for the `WALK_VERSION` raise.
4. **Change that would have saved most:** builder.md should say that a change to any prover or bounds file must also raise `WALK_VERSION` in `bounds_proven.nika`, done before the first cycle.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | the checker does not catch a call to a `ref mut self` method from a `ref self` method; it shows up only as rustc E0596 at build time.`
   - The I7 cause it gave was right in spirit: the fact missing was `j >= 0`, and it was missing from every refutation site, not just the solver. So the issue was otherwise `complete`.
6. **Traps for the next builder:**
   - `Fact: Core | a change to a prover_*.nika or bounds_*.nika makes pre-push's walk-version red until WALK_VERSION in bounds_proven.nika is raised (x when a kept walk may now be wrong), so raise it before the first lower-std cycle.`
   - `Fact: Core | bounds_walk.nika and prover_state.nika were not in nikaia fmt style at 989bbc694 (2026-12-19), so fmt a HEAD copy first and commit its format alone.`
   - `Fact: Probes | scripts/probe.nika --file accepts only a path below the working directory, so run a scratch probe with target/fast/nikaia run F.nika from its own directory.`
   - `Fact: Lowering and lower-std | calling a ref mut self method from a ref self method passes lower-std and fails only in cargo build (E0596), so cargo check right after the first lower-std.`
7. **For the next builder in this area (Ledger and bounds proofs):**
   - `Fact: Ledger and bounds proofs | an NK1207 refutation must go through ProverState::refuted_through_loops (prover_state.nika), never refuting_values on scope.facts alone, which lacks loop invariants (#3611, commit 8195f4a8, 2026-12-19).`
   - `Fact: Ledger and bounds proofs | a lower-std cycle after a bounds_walk.nika change took about 10 minutes per round on 2026-12-19 (run issue-3611).`
