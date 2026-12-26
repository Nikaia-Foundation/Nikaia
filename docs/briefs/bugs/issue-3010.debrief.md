1. **What cost the most:** the bootstrap. Adding the `requires` made `lower-std` (old and new binary) refuse std's own call at runtime/hash.nika:310. So no lowered file was rewritten, and the first cycle did nothing. After that, it took a while to find the real cause: a `mut` list param handed to a std callee loses its length name, because of the `kept`/readers check in prover_walk.nika.
2. **What I looked up that the brief could have handed me:**
   - The parameter loop in prover_walk.nika (about line 640) and the `scope.mutables` machinery.
   - ADR-prover-walk-v1 D1. I first cited D2, which is wrong.
   - That std.contracts is `include_str`'d, so a contract change needs a rebuild.
   - That hash.rs still panics without the SHA extensions.
3. **Checks:**
   - Ran: probe matrix (guarded, unguarded, clone, local, user, vacuity), test filters `length` (both settings), `precondition` and `a_std_precondition`, `cargo fmt`, pre-push.
   - Wasted: one build cycle before the bootstrap, and `nikaia test --bless`, which does not write a new refusal test's `.stderr`.
4. **One change that would save the most:** builder.md should say that a new std `requires` std itself calls needs a bootstrap: take it out, build, run `lower-std`, put it back, build, run `lower-std`.
5. **What the issue lacked:**
   - `wrong I7`: the issue blamed the reading of `requires` over `NAME.len()`, but that already worked. The cause was the `mut` param losing its length name when it is handed to a std mut parameter.
   - `broke I5`: the issue asked for `panics = false`, but the Rust side panics in a build without SHA. Nothing in the issue backed `false`.
   - `knowledge: Lowering | a contract that std's own code must satisfy is refused by lower-std before the prover fix is lowered.`
6. Traps the next builder will meet:
   - Fact: Lowering | Adding a std.contracts `requires` that std's own `.nika` calls needs a bootstrap: build without it, run `lower-std`, restore it, build, run `lower-std`.
   - Fact: Core | `nikaia test --bless` does not create the `.stderr` of a new refusal test; write it from `nikaia check` output run in tests/compiler.
   - Fact: Core | `$NIKAIA_OLD` embeds the old std.contracts, so it cannot show a fails-before for a contract change; test with HEAD's prover plus the new contract.
7. What the next builder in this area needs first:
   - Fact: Ledger and bounds proofs | A `mut` list param's length is followed like a `let mut` list's (`scope.mutables`, prover_walk.nika param loop) since dde7b60f (2026-12-05); refusals that used to say "`a` is not a whole number the prover reads" now say "nothing before it shows it".
