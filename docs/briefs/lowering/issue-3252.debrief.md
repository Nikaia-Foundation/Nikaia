1. **Most time:** waiting on the `lower-std`, build and fixpoint cycle and the two `--both-settings` and `match` test runs, not turns. The cause itself took about four turns: lowering the probe and a non-boxed twin, then comparing the two `.rs` files, showed it at once.
2. **Looked up:** where `emit_core_match.nika` lives now, the signatures of `emit_core_arm_pattern_written` and `emit_core_pattern_written` (what `wild` and `collect` do), and that ADR-094 is archived (I learned this only when pre-push's adr-refs check went red).
3. **Checks run:**
   - Useful: the probe lowered with `nikaia lower`, one cycle, the new test under both settings, the fails-before run on `$NIKAIA_OLD`, the `match`/`arm`/`boxed` filters, and pre-push.
   - Wasted: `scripts/probe.nika --file` with an absolute `/tmp` path (refused), and one no-op `sleep` call.
4. **One change:** the facts should say that `scripts/probe.nika --file` takes only a path relative to the working directory, and that `nikaia lower` on a scratch file plus a twin of the working shape shows an emitter defect fastest.
5. **What the issue lacked:**
   - `wrong I3`: it cites ADR-094 D7, which is archived; the live record is ADR-views-v5 D33. My report used `I3` without checking which rule in `docs/issues.md` covers cited decisions, so the number may be wrong.
   - `wrong` location, rule number unchecked: it names `crates/nikaia-std/src/compiler/emit_core_match.nika`, but the file is `crates/nikaia-compiler/src/emit_core_match.nika` (moved in #3660). My report left this point out.
   - The suspected cause was right.
6. Traps the next builder will meet:
   - `Fact: Core | scripts/probe.nika --file refuses a path outside the working directory, so run a scratch probe with plain "nikaia run F.nika" from its directory or copy it under target/.`
   - `Fact: Tests and the gate | A test comment citing an archived ADR (e.g. ADR-094) turns pre-push's adr-refs check red; docs/history/adr/README.md maps it to the live record.`
   - `Fact: Tests and the gate | Fixing a defect that has a known test under tests/compiler/tests/known/ means deleting that file pair (git rm, listed under Files:) when the new test carries its case.`
7. Work-area facts:
   - `Fact: Lowering and lower-std | A taking arm (ADR-views-v5 D33) is written in emit_core_match.nika's arm loop of emit_core_match, and D5 boxed nests come from emit_core_pattern_written with collect=true plus emit_core_arm_body_led(nest_count); one compiler-file change re-proved a few nikaia.proofs entries (2026-12-19, 46d4d5fd).`
