1. **Most time:** the `lower-std`, build and `lower-std` cycle, about 10 minutes of waiting. It took few turns. Nothing else was costly, because the probe and the cause were quick.
2. **Looked up:** where an index's receiver type is known. That is `check_core_index` in `check_core_places.nika`, not `check_arith.nika`. I also looked up the existing helper `the_command_line` in `check_types.nika`. Grepping `cli::Args` in `compiler/*.nika` found both. The brief could have named them.
3. **Checks run:** the probe on `$NIKAIA_OLD`, one build cycle with its fixpoint, the three touched tests blessed, the new test's fails-before run on `$NIKAIA_OLD`, a grep of `it`/spec for the old text (it found nothing), and pre-push. None was wasted. I skipped clippy and `cargo fmt` because no Rust changed.
4. **One change:** the issue's *Files and limits* should name the function where the type is known (`check_core_index`), not the function that reports the generic fallback. Also, builder.md could say a refusal pushed at the same span suppresses a later NK1245 (`an_error_stands_at`).
5. **What the issue lacked:**
   - `wrong I11`: the file to change is `check_core_places.nika` (`check_core_index`), not `check_arith.nika`. `a_value_of_no_known_type` sees only the expression, not the receiver's type.
   - `broke I11`: it did not list the two existing `.stderr` baselines whose text changes (`an_index_of_cli_args_by_an_open_number_is_refused`, `a_raw_sink_warning_leaves_an_untold_type_refused`).
6. **Traps:**
   - `Fact: Core | A refusal that should replace NK1245 for a typed but unreadable value goes where the type is known (e.g. `check_core_index`), with `state.flow.unknown_said += 1` and a return of `Ty::Unknown`; NK1245's generic fallback then stays silent through `an_error_stands_at(span)`.`
   - `Fact: Tests and the gate | Changing a refusal's text: grep `tests/compiler/tests/*.stderr` for the old title with the subject (e.g. "tell what type `args"), since baselines outside the issue's named test pin it too.`
7. `Fact: none`. I worked in no topic section.
