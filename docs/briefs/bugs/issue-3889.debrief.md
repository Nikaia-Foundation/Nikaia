1. **Most time:** three build and `lower-std` cycles, one slowed past a 10-minute timeout by the driver's parallel jobs. **Most turns:** finding the right layer. I designed a checker type plus an `AsRef` barrier in the emitter, until the `handedon` probe showed that the tier pass already types an untyped `let` (`adopt`).
2. **Looked up:** how `text_tiers.nika` declares an empty `let` (`adopt`, `tw_declare`), the text of ADR-135 D2, the earlier fix a2656f0303 (#3458), and the format of a known-defect file.
3. **Checks:** about 40 probes on the old and new binaries, typed twins, `tests/compiler` filters, `it` `list_literal::` and `text_tiers::`, pre-push and clippy. **Wasted:** the first full cycle, since the checker fallback was unreachable and sets were not covered; the filters `empty_map` and `empty_set`, which matched nothing; a second clippy run, because my filter cut off its result.
4. **One change:** in `builder.md`, say "for an inference defect, run each probe beside its twin with the type written, and compare the lowered `let`, before choosing where to fix". That would have shown the tier pass first.
5. **Issue** (I judged from the rules quoted in the brief and did not open `docs/issues.md`):
   - `broke I5`: the probe calls `s.len()` on text, which stops at NK1383 before it reaches the defect.
   - `broke I7`: it names only the `ref String` form; `Bytes`, lists, sets, `Vec()`, kept and returned elements failed too.
   - `knowledge: Lowering and lower-std | The text-tier pass writes a type on an untyped empty let (adopt, adopt_walked, tw_declare), so the checker and emitter see it as written.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A fact recorded late in check_arguments is missed for lent arguments, because earlier branches continue; record it beside constant_fits.`
   - `Fact: Lowering and lower-std | The tier pass sees only this file's function signatures, so a rule there needs a checker fallback for callees in another file or std.`
   - `Fact: Core | Run nikaia fmt on a scratch copy of text_tiers.nika or check_core_stmt.nika and take over only your hunks, since it rewrites untouched parts (#4100).`
7. **Same area:**
   - `Fact: Empty-container inference | Key files: text_tiers.nika (adopt_walked, empty_run_made), check_core_stmt.nika (check_core_stmt_an_empty_element_typed), check_buildtime.nika (NK1153).`
   - `Fact: Empty-container inference | A walked empty list whose element is used only by a generic parameter or t.contains(x) still ends in NK1343 "type annotations needed" (2026-12-24, 5bdde3a1); the comment on an_empty_list_with_no_element_type leaves such uses to rustc on purpose.`
   - `Fact: Empty-container inference | After the text_tiers.nika change, lower-std with the new binary took 2m27s (2026-12-24, working tree before 5bdde3a1), and over 7 minutes beside the driver's jobs.`
