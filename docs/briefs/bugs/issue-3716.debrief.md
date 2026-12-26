1. **What cost the most:** the NK1104 side defect. My first helper returned `ref Type?` from a list that a `match` arm had bound, which cost one build cycle. Narrowing it with six probes and tracing it into `check_boundary.nika` took about 10 more turns. Reading `keeps.nika` to find where variant part types could come from took roughly 8 turns.
2. **What I looked up:** where variant part types are available in the keep walk (`ParsedView.items`, `VariantFields`, `written_ty`, `keeps_a_copied_scalar`). I also checked that `KeepsBody` is built in exactly one place, so a new field touches one literal. The issue named the function but not the type helpers.
3. **Checks:**
   - Ran: the issue's probe on `$NIKAIA_OLD`, five shape variants, a String control probe, the known test before and after, `--known`, two filtered tests under both settings, `pre-push` (expectations: 970), and `clippy -p nikaia-compiler`.
   - Wasted: the first full cycle. The new binary's `lower-std` repeated the old binary's refusal, and running the old binary's `lower-std` alone before the build would have caught it in seconds.
4. **Change that would have saved the most:** in builder.md, make the cycle's first step run the old binary's `lower-std` alone, and only then chain the build. The facts already advise this, but the prescribed one-call cycle builds anyway.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | keeps.nika has no types for match-bound names; the copy check for a variant part must read ParsedView.items via written_ty + keeps_a_copied_scalar.`
   - Otherwise complete: the probe, the trace and the ADR were all there and correct.
6. Fact: Lowering and lower-std | Returning `xs[k]` as a `ref T?` result, where `xs` is a name bound by a `match` arm, draws NK1104 (`a_place_of_a_lent_parameter` counts only parameters and `for` loops over them), so return through `let one = xs[k]` or avoid ref returns.
   Fact: Core | The prescribed cycle chains the build after the old binary's `lower-std` even when it refused, so a refusal costs a full build; check the first `lower-std` output before building.
7. Fact: none
