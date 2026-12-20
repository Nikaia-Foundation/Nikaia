1. **Most turns and time:** narrowing the trigger shape inside std. Each variant of `text_tiers.nika` cost a whole `lower-std --bounds` run of about 6.5 minutes. The trace showed the guard was never assumed, but not why. Small standalone `check --bounds` probes found the cause within a few turns once I started using them.
2. **Looked up:** `callee_params`, `hands_on` and `changed_by` (the place a call's arguments are counted as changed). Also the `.bounds` test format, and that a `mut i64` parameter does write back to the caller (so not every int argument is safe). None of these were in the brief.
3. **Checks:** useful were `check --bounds` on standalone probes, `--bounds-trace`, the cycle with its fixpoint, the new test under `--both-settings`, clippy, fmt and pre-push. Wasted were the first trace on a stale line (2369) and the HEAD-copy `lower-std --bounds` run on variants, which a standalone probe would have replaced. The `check_takes` probes did not reproduce, and the run ended there.
4. **One change:** builder facts should say "reduce a std bounds site to a standalone `check --bounds` probe first; `lower-std --bounds` is the last resort."
5. **What the issue lacked:**
   - `broke I7`: the cause was unmarked ("a trace of `loop_record_of` would settle it"). The real cause was in `changed_by`/`callee_params`, not `loop_record_of`.
   - `rules-gap`: the issue merged two sites with different causes (`flow_payload` and `check_takes`) into one Found.
   - `knowledge: Lowering | --bounds-trace FILE:LINE needs the current line; std lines shift between commits, so re-grep the line before tracing.`
6. Traps the next builder will meet:
   - `Fact: Ledger and bounds proofs | A call whose callee is not a known free function or recorded constructor (callee_params gives null) counts every argument that is a plain name as changed, so a loop counter handed to it loses its guard.`
   - `Fact: Ledger and bounds proofs | A test of bounds output is tests/compiler/tests/NAME.bounds beside NAME.nika, holding the check --bounds lines with the path written tests/NAME.nika and no "written without their check" suffix.`
7. For the next builder in the bounds area:
   - `Fact: Ledger and bounds proofs | The key files are bounds_walk.nika (bounding_while, changed_by), bounds_shape.nika (callee_params, hands_on) and bounds_frame.nika (bounds_around, BoundsBeside).`
   - `Fact: Ledger and bounds proofs | lower-std --bounds takes about 6.5 minutes, writes nothing and has no file filter; check --bounds FILE takes seconds (2026-12-09, 5db6cea88).`
   - `Fact: Ledger and bounds proofs | check_takes.nika:2496 still leaves its guard unassumed after 4fc451f4 (trace facts: at >= 0, no at < len); a standalone repro is still missing (2026-12-09).`
