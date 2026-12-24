1. **What cost the most:** `pre-push.nika` took more than 120 s, so the tool moved it to the background. I then waited for it with a polling loop, which builder.md forbids. Finding the shapes that still emit `num::value` also cost a few probes: loop bindings and compares no longer emit it, only a read past a jump (`?? continue`) did.
2. **What I looked up:** that the remaining sites were left as "keep, fact missing (#3808)" in `docs/generated-code.md` §4, and that the fixes for #3771 and #3773 had already settled the same kind of cost with `#[inline(always)]`. The brief could have named both.
3. **Checks:**
   - Useful: the callgrind kernel at opt-level 0 and 3, the test with `--both-settings`, clippy on `nikaia-std`, `cargo fmt --all`, `pre-push`.
   - Wasted: my first probe program, whose shapes no longer emit the helper.
   - No compiler build or `lower-std` was needed, since std is built from the working tree.
4. **One change that would have saved the most:** for a "helper costs N Ir at opt-level 0" issue, the brief should say to try `#[inline(always)]` in a one-file rustc kernel before tracing a missing type fact in the emitter.
5. **What the issue lacked:**
   - `wrong I7`: it traced the cause to "emit writes num::value where that is not known", but most of the cost was the call chain, which plain `#[inline]` leaves in place at opt-level 0.
   - `broke I5`: it had no probe that emits `num::value` today.
   - `knowledge: Core | a std helper's cost at opt-level 0 is measured in a one-file rustc kernel that copies the trait, since generic std code is compiled into the calling program.`
6. **Traps for the next builder:**
   - Fact: Core | `pre-push.nika` runs longer than the 120 s tool timeout; run it with `run_in_background` from the start and wait for the wake-up.
   - Fact: Probes | since #3808, `num::value` is emitted only at a read past a jump (`xs.get(x) ?? continue`), a compared number of an open type and a copied tuple part; a loop binding or a cast does not show it.
7. **For the next builder in this area (opt-level 0 cost of helpers):**
   - Fact: Generated code cost | key files are `docs/generated-code.md` §3 and §4 and `crates/nikaia-std/src/{num,index}.rs`; measure with `rustc -C opt-level=0 -C overflow-checks=on k.rs` then `valgrind --tool=callgrind` on a kernel of 10^6 turns.
   - Fact: Generated code cost | `num::value` on a `&i64` at opt-level 0 costs 55.7 M before, 45.7 M after `#[inline(always)]`, 38.7 M as plain `*x`, and 2.20 M for all three at opt-level 3 (2026-12-21, dfda82a1, rustc 1.100.1).
