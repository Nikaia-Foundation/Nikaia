1. **Most time:** two lower-std/build cycles (about 8 minutes each). The first fix proved `xs[j]` but not `j += 1`. Tracing line 13 with `--bounds-trace` showed two more causes: the axiom-to-old-value link was missing, and the `if`-join had no loose hull. A trace of line 13 before the first cycle would have found all three causes at once.
2. **Looked up:** I had to find ADR-prover-loops-v1 D13 and found-facts D8 (`docs/specification/adr/adr-prover-*.md`) and where growing counters live (`bounding_assign`, `bounding_grow`, `bounding_if_join` in `bounds_walk.nika`). I also had to work out that a test opts into a bounds report with an empty `.bounds` file plus `--bless`.
3. **Checks:** I ran the probe on old and new binaries, the variant probes, the new test (fails before, passes now), eight `--filter` groups (537 tests), clippy, pre-push and the `lower-std` fixpoint. Wasted: `lower-std --bounds | grep` for the std sites printed nothing that matched, so I learned nothing about them. The first test run without a `.bounds` file was wasted too.
4. **Brief change:** for prover issues, tell the builder to `--bounds-trace` every checked line of the probe before the first edit.
5. **What the issue lacked:**
   - `broke I7`: the Found named no cause, and its hint ("D8's found postcondition gives no lower bound") was only part of it; the real gap was three places in `bounds_walk.nika`.
   - `rules-gap`: the real-site line numbers (`migrate_print_throws.nika 53`, `sysroot_package.nika 158`) were stale, and no rule asks for a commit next to a line number.
   - `knowledge: Probes | a test pins a bounds report only when an empty NAME.bounds exists before --bless`.
6. **Traps:**
   - Fact: Probes | `nikaia test --bless` writes `NAME.bounds` only when the file already exists, so create it empty first (`: > NAME.bounds`).
   - Fact: Ledger and bounds proofs | `--bounds-trace LINE` on each checked line shows the facts held there, and a `was#N` with no tie to `name#k` means an axiom lost its link to the old value.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Growing counters are checked in `bounding_assign`, and the facts past an `if` are joined in `bounding_if_join` and `bounding_hull_join` (`bounds_walk.nika`); the measure is `nikaia check --bounds [--bounds-trace N] F.nika`.
   - Fact: Ledger and bounds proofs | After an edit to `bounds_walk.nika`, the old binary's `lower-std` took 1m43s (2026-12-14, base b556447de, commit 9437ae80), not the 10+ minutes `builder.md` warns of.
