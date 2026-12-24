1. **Most time:** the two `lower-std` + build cycles. The second one was needed only because the first `assert` precondition was lowered to `();` with unchecked reads, which I saw only after building. The first package-wide `nikaia check --unproved-checks=error` also went past the 120 s tool timeout.
2. **Looked up:** how a precondition is written (Part III 14.2: an `assert` at the top of the body), how earlier ratchet fixes did it (commit 2fdd61a84: a guard where the value arrives), and the Rust caller in `crates/nikaia/src/bounds_report.rs:239`. The brief could have said that the caller is the Rust host.
3. **Checks:** the package unproved check (twice), `unproved.nika --check`, the graph and trace program tests, `pre-push`, and `clippy -p nikaia-compiler`. Wasted: the first cycle, built on the `assert` form.
4. **Most useful change:** say in builder-facts that a precondition on a `pub fn` the Rust host calls is never checked, so an entry guard is needed there.
5. **The issue:**
   - `broke I7`: the issue offers "a `requires` or a check at the entry" without saying that a `requires` is unsound for a function the Rust host calls.
   - `knowledge: Ledger and bounds proofs | an index stored in a list of structs (port.place) cannot be proved through a Vec; it needs a guard at the read or a walk over 0..<len.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | an entry assert on a pub fn of crates/nikaia-compiler called only from Rust lowers to "();" and turns the reads after it into unchecked proven::read, so a Rust caller is not covered; use a guard that returns instead.`
   - `Fact: Core | nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error takes about 2-3 minutes, so run it in the background or with a 600 s timeout.`
7. **Next builder in this area:**
   - `Fact: Ledger and bounds proofs | the compiler's ratchet is nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src, with the ledger in crates/nikaia-compiler/src/nikaia.unproved; on 2026-12-21 (after 7918761d) it still reports growth in bounds_walk (overflow 148/147), cexport (index 32/31), cexport_wasm_js (index 22/0), fold_bound (overflow 13/7) and package_plan (overflow 3/2).`
