Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_found_relation_bounds_a_result_below_twice_a_length.nika tests/compiler/tests/a_found_relation_bounds_a_result_below_twice_a_length.stdout tests/compiler/tests/a_found_relation_bounds_a_result_below_twice_a_length.bounds
Commit: bounds: a callee's found relation of its result may end at a multiple of a length (ADR-prover-found-facts-v1 D8 with D15's end)
Body: Two causes, both needed. (1) `x << k` was no term of the walk (only a range), so `return v << 1` gave no relation at all, and `self.assign(k << 1)` did not prove a `l < 2 * xs.len()` claim: bounding_doubled now makes it a number of its own (`shifted#`) with `r == 2^k * x` where no bit is lost, and of an unsigned type `0 <= r <= 2^k * x` and inside the type whatever is lost. (2) The traced cause of the issue: BoundsReturns gains `scale` (the largest `2^k` of `x << k` or `c` of `c * x` in a return's value, fixed before the rounds) and `scaled` (positions where `result < scale * p.len()` holds at every return), asked and dropped by the rounds as `within` is; the call reads it in bounding_relations_of and bounding_derived_side. A field's scaled relation is also looked for of a `ref mut self` method whose body keeps that field's length (length_stays), which the issue's probe needs (`pick(ref mut self)`); `within` is unchanged. Probe (issue's, `check --bounds`): before `22 self.value[…] checked: a parameter whose callers do not prove a bound (ADR-prover-found-facts-v1 D11)`, after `proved` with `derived assign: l < 2 * self.value.len(), proved at the calls on lines 27`. A `pick` that pops `self.value`, and one returning `v << 2` against `assign`'s `>> 1`, stay checked.
Fixes: #3413
Pushed: local dac077935eacb61780e8cf5f7938fab642bfcc62
Tests: new a_found_relation_bounds_a_result_below_twice_a_length (both settings) green; on $NIKAIA_OLD its two `self.value` sites were checked (lines 28, 58). 19 .bounds tests naming `<<`/D8/D15/D31 green (a_shift_a_flip_and_a_quotient, a_found_rule_bounds_a_list_below_twice_another_length, an_element_handed_back_keeps_its_lists_ends, ...). lower-std fixpoint stable; ledgers.nika --check: all current.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Bounds: a callee's found relation of its result may end at a multiple of a length (ADR-prover-found-facts-v1 D8, #3413): `return v << 1` (or `2 * v + 1`) of a `v < self.value.len()` now proves `self.value[l >> 1]` in the callee the result is handed to; `x << k` is a term of the walk.
Issue: wrong I7: the Found named only the coefficient-1 end of BoundsReturns.within; `v << 1` was also no linear term (bounding_lin had no Shl arm), and a `ref mut self` callee is refused any field relation, so the widening alone would not have proved the probe
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.3G, / 32G free; no new cache entry over 100 MB)
Reviewed: af3a8ddd8b495b2e1c2821857c6d419e9063a438a341d9a6cb9d4a19dcd6aa87
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
