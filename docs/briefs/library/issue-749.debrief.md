1. **Cost:** waiting, not searching. The biggest single item was the `it` run that included `sysroot::` (1,594 s). After that came four `lower-std`/build cycles, because I split two commits out of one `.nika` file, and three pre-push runs of step 1 (one red on `NK1350`, one killed).
2. **Looked up:** ADR-285 D13 against ADR-315 D4 (they contradicted each other), the emitter's `checked_` branch in `emit_core_calls.nika`, the `runtime/*.nika` pattern, and how `?.` binds `__nikaia_it` (`emit_core_places.nika`).
3. **Checks:** both new tests on the old and new binary and under both settings, 42 `wide`/`span` neighbours, clippy twice, `it` filters, pre-push. Wasted: `sysroot::` (the fixpoint and CI cover most of it), and two test runs lost to my own test's mistakes (a list used after `map`, `f64::NAN`), which `check` on a probe would have shown in seconds.
4. **One change:** `builder.md` should say to run `scripts/warnings.nika` on the changed `.nika` files before the first long check. The `NK1350` cost a full extra cycle.
5. **Issue:**
   - `wrong I5`: step 3 writes `f64::NAN`, which is no name in Nikaia (`NK1245`).
   - `rules-gap`: ADR-315 D4 said the opposite of the cited rule, and the issue didn't name it.
   - `knowledge: Lowering | A method after ?. is emitted with no receiver, on __nikaia_it, which is the value or a reference to it.`
6. **Traps:**
   - Fact: Lowering | An emitter branch that passes `__nikaia_it` by value (`as`, `try_from`, a runtime function) reads it with `emit_call_reached_value`, since after `?.` it may be a reference.
   - Fact: Core | `self.facts.method_callees[on_node]?.clone() ?? ""` bound to a name that is only read draws `NK1350`, which pre-push counts as red; write it without `?.clone()`.
   - Fact: Tests and the gate | `f64::NAN`, `f64::INFINITY` and `f64::MAX` are `NK1245`; a test gets not-a-number from `text::parse_f64("nan")` and an infinity from `1.0 / 0.0`.
7. **Work area (number conversions):**
   - Fact: Number conversions | Entries are in `std.contracts`, names in `emit_text.nika` (`checked`, `truncating`), emission in `emit_core_calls.nika`, and the `f64` range checks in `runtime/float_checked.nika`.
   - Fact: Number conversions | `it` with `number_methods:: overflow:: contracts::` ran 81 tests in 2.11 s, build excluded (2026-12-23, 38c32690); adding `sysroot:: touch_sets:: specification::` took 1,594 s (2026-12-23, before the commits).
