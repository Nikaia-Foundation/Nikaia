1. **Most turns:** finding the real cause. The issue blamed the lowering's last-use choice, so I first read the emitters (emit_core_flow, emit_core_calls) and check_core_method. The fault was actually in the checker's `a_lookup_key_lent`. After that, one cold cycle plus a fixpoint build and clippy took most of the wall time.
2. **Looked up:**
   - ADR-279 D5 (a `??` whose answer is only read lends its left side).
   - Where pending coalesces get resolved: `a_pending_coalesce_is_lent` in check_references.nika, and `coalesces_not_lent_are_taken` in check_takes.nika.
   - `std.contracts` writes lookup keys as `key: ?`.
   - Probe syntax: `use std::collections`, `collections::HashMap`, `mut all: Vec[String]`.
3. **Checks run:**
   - The probe on the old binary, and the new test on the old binary (it drew NK2105, so it fails before the fix).
   - The cycle with its fixpoint, the test with `--both-settings`, probes p1/p5/p6, fmt, clippy, pre-push, then commit with a dry run first.
   - Wasted: reading the emitter code, and probes p2–p4 (shape variants that only confirmed the same cause).
4. **One change:** builder.md could say "an NK2105 or E0382 on an option's `??` goes through `pending_coalesces`; start at `a_pending_coalesce_is_lent` and its callers". That would have saved about 15 turns.
5. **What the issue lacked:**
   - `wrong I7`: it named the lowering's last-use choice as the cause. The cause is that the checker's `a_lookup_key_lent` never lent a pending `??`.
   - `broke I7`: the cause was not marked `suspected`, and no settling check was given.
   - `rules-gap`: a straight-line shape that draws NK2105 is much smaller than the issue's probe, and nothing asks an issue to try one.
6. Facts for the next builder:
   - Fact: Lowering | A `??` lent to a lookup lowers to `nikaia_std::index::or(o.as_deref(), || "")`; `&index::or(o, || "".into())` in lowered output means the checker took the option instead of lending it.
   - Fact: Core | `scripts/probe.nika` refuses a probe file in the scratchpad (outside the working directory); run `target/fast/nikaia run p.nika` inside the scratch directory instead.
7. Fact: none
