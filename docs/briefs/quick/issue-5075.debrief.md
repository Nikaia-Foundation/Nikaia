1. **Cost:** four `lower-std`/build cycles of about 10 minutes each. The first held only the nullable fix. Its probes then showed a silent loss of assigned parts, and the guard, nested-arm and warning fixes took the others. I also twice had two `lower-std` runs going at once, and a `pgrep` wait loop used up a 600 s call.
2. **Looked up:** how a taking arm is built (`parts_taken_out_of_a_mut_parameter`, `parts_an_arm_gives_out`, `a_part_left_out`, the taking branch of `emit_core_match`), the facts `taken_parts` and `view_derefs`, and ADR-views-v5 D18, D20 and D33. The #4969 report named only some of these.
3. **Checks:** probes on the old and new binary, fixpoint, fails-before, 7 `tests/compiler` filters (728 passes, with overlap), 33 `it` tests, clippy, pre-push (1144 expectations). Wasted: one `lower-std` killed as a duplicate, one overlapped, and a clippy run whose result `head -20` cut off, so I ran it again.
4. **One change:** have builder.md ask for the neighbour probes (part assigned, guard, `return match`, nested arm, tuple) before the first build of any `match`-arm fix. I wrote most of them during or after it.
5. **Issue lacked:**
   - `wrong I7`: the stand-in was asked for the `T`, not the `T?`, so teaching `a_placeholder` nullables alone would have changed nothing.
   - `broke I7`: other forms of the cause (tuple, guard, struct in a nullable) were not named.
   - `knowledge: Lowering and lower-std | An arm that takes parts out of a mut place replaces the whole value and binds the parts by value, so an assignment to a part there never reaches the place.`
6. **Traps:**
   - `Fact: Core | A wait loop on pgrep -f "nikaia lower-std" also matches shells whose command line holds that text; wait with tail --pid=PID -f /dev/null.`
   - `Fact: Core | A background cycle prints NEW before its last lower-std ends, so wait for the git status lines before editing a .nika or starting another lower-std.`
   - `Fact: Probes | nikaia test --bless writes no missing .stderr; create it empty first.`
7. **Same work area:**
   - `Fact: Parts taken out of a mut place | Start in check_reads.nika (parts_taken_out_of_a_mut_parameter, parts_given_back_in_place), check_takes.nika (a_part_left_out, NK2108) and the taking_arms branch of emit_core_match.nika.`
   - `Fact: Parts taken out of a mut place | Check with nikaia test --project tests/compiler --filter for mut_, match, _arm, part, given_back, return and nullable: all green, under 7 minutes together (2026-12-25, 1be8a36e).`
   - `Fact: Parts taken out of a mut place | A read of the place while a part is out still shows the stand-in, and a boxed part that is handed on and then assigned is refused with NK2108 (2026-12-25, 1be8a36e).`
