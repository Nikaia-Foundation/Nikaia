1. **Most time:** the probe, not the fix. My first two probe versions limited `pos` with `if` guards (`||` chains, then one `if` per condition). The prover read neither, so even `first()` stayed checked. Bounding with `p & mask` and `m & 0xFFFFFF` worked. The `lower-std` cycle, which re-proves std after a `bounds_*.nika` change, was the longest wait, but it couldn't be avoided.
2. **Looked up:** where `std` method facts live (`std.contracts`, `ensures` / `ensures_each`), how they are read (`bm_each` in `bounds_matched.nika`) and applied (`bounding_each` in `bounds_walk.nika`), and how `.bounds` tests are recorded.
3. **Checks run:** `--bounds` on the bench and the probe, the `lower-std`/build cycle, the fixpoint, `test --both-settings` on the new test and the `find_all`/`simd`/`positions` tests, clippy, fmt, pre-push. Wasted: the two probe versions with `if` guards, and the first `--bless`, which wrote no `.bounds` file.
4. **One change:** a Ledger-and-bounds section that says "a `std` result fact is a line in `std.contracts`; check it is there before adding one" would have taken me straight to the real cause.
5. **What the issue lacked:**
   - `wrong I7`: it says the positions have no lane-count fact, but `std.contracts` already states `0 <= item < 64`. The fact was dropped because the mask was a call written inline, not a name.
   - `broke I7`: it gave no settling check. A named-mask variant shows the cause in one probe.
   - `knowledge: Ledger and bounds proofs | std method result facts are std.contracts entries (ensures, ensures_each), read by bm_each and applied in bounding_each.`
6. **Traps for the next builder:**
   - `Fact: Probes | the bounds walk does not take a bound on a parameter from an early-return guard (even split into single ifs); bound it with & (let pos = p & mask) instead.`
   - `Fact: Core | nikaia test --bless writes a test's .bounds only if that file already exists; touch NAME.bounds first.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | target/fast/nikaia check --bounds benches/map/reference.nika (under 1 s) lists each site; since fa3d4447 (2026-12-13) lines 202 and 234 pos + bit are proved.`
   - `Fact: Ledger and bounds proofs | bounding_each in bounds_walk.nika applies ensures_each to a for over a std sequence; a receiver that is a call now keeps the facts, its self.len() an unknown number (fa3d4447, 2026-12-13).`
