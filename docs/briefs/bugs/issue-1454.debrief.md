1. **Most cost:** first, finding where a door's parameter gets its type and how its view is emitted. Second, a design detour about typing the parameter as a plain value, which I dropped. Third, an open number (`SharedMut(4)`) types its content as `Ty::Unknown`, which only showed after a build cycle.
2. **Looked up:** ADR-281 (D10, D17) for doors, and NK1131's wording in `door_field_handed_out_is_refused`. Also where the two door blocks are checked (`check_core_method_called` and `check_core_args_door_block`), and that `copied_item_params` already makes the emitter write `|&c|`.
3. **Checks:**
   - Run: two build cycles, the probes `a`/`b`/`c`/`d`/`f`, the new tests in both settings and against the old binary, `--filter door` (9), `access` (6), `lock` (37), `cargo fmt`, and pre-push.
   - Wasted: the first `nikaia run` of a test file, which is refused because tests run under `nikaia test`. Also a `--bless` that writes no `.stderr` (`--bless-stderr` does), and a filter loop that hit the time limit (exit 144).
4. **One change:** builder.md should say that a test program runs with `nikaia test --project tests/compiler --filter NAME`, and that a refusal is recorded with `--bless-stderr`, not `--bless`.
5. **Issue gaps:**
   - `wrong I5`: the issue quotes rustc's "mismatched types"; today the message is "lifetime may not live long enough".
   - `broke I7`: the issue names no cause and marks none as suspected (the door block's parameter is `&T` and its tail gets no deref).
   - `rules-gap`: "the checker's rule for a view leaving a door applies" names no NK code; it is NK1131.
   - `knowledge: Core | an open number's lock (SharedMut(4)) types its content as Ty::Unknown, so a check keyed on number types misses it`.
6. **Facts:**
   - `Fact: Core | a test in tests/compiler/tests runs with nikaia test --project tests/compiler --filter NAME; nikaia run refuses the file, and --bless-stderr, not --bless, writes a refusal's .stderr.`
   - `Fact: Lowering | the emitter writes the closure pattern |&x| for each (closure id, position) in facts.copied_item_params; reuse it rather than adding a deref fact.`
7. **Doors area:**
   - `Fact: Doors | access is checked in check_core_method_called (around line 629), access_all/update_all in check_core_args_door_block; emission is in emit_core_args.nika (around line 2733) and emit_core_calls.nika (around line 1748), 2026-11-21, a072f11.`
   - `Fact: Doors | a door's parameter over a bool is still a view, so if b inside access draws NK1108 (filed as Found, 2026-11-21, a072f11).`
