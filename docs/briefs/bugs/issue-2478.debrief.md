1. **Most turns:** two neighbouring tests crashed the compiler. `a_view_pushed_from_a_nested_literal_list_is_refused` came from an EitherText list, `cli_args_walked_by_name` from a missing borrow. Both came from my list-push conversion being too broad. I tried two narrowings that didn't fix it before restricting the conversion to fields. Each try cost a full rebuild cycle of about 10 minutes.
2. **Looked up:** where text gets its owned or view type, which is the tier pass in `text_tiers.nika` (`flow_value`, `put_into_container`), not the checker. Also ADR-views-v4 D5, D32 and D37, ADR-094 D1 (the `lent_args` fact), and the fact that `check_arguments` compares against the unbound `$T`.
3. **Checks:**
   - Useful: the probe matrix of about 30 shapes on each cycle, the test filters (push, walk, kept, stored, lent_field), the new test with `--both-settings`, and `pre-push`.
   - Wasted: two cycles on wrong narrowings. A final run of the new test against `target/bins/13a7f74c2b2b` also told me nothing, because that binary was built from my edited tree, not HEAD.
4. **Change that would have saved the most:** builder.md should say to copy `target/fast/nikaia` to the scratchpad as `old-nikaia` before the first build. A clean binary for the "fails unfixed" check is then always there.
5. **What the issue lacked:**
   - `wrong I7`: it puts the cause in the checker's NK2106. The cause is the tier pass: `flow_value`'s unkept conversion from the fixes for #1287 and #1144 makes the part owned, and nothing converts it to a view in struct fields or lists.
   - `wrong I7`: the supervisor's comment cites commit aba7482c, which does not exist.
   - `broke I5`: it names no existing test that must stay refused. `a_view_pushed_from_a_nested_literal_list_is_refused` forbids the bare `out.push(s)` into `Vec[String]`.
6. **Traps:**
   - Fact: Core | A binary under `target/bins/<sha>/` is built from the working tree at that moment, not from the commit its name gives, so it is no clean unfixed compiler.
   - Fact: Lowering | Whether text is owned or a view is decided by the tier pass in `text_tiers.nika` before the checker runs, so an NK2106 or NK1106 on lent text usually has its cause there.
7. **Work area (views and text tiers, a new topic):**
   - Fact: Views and text tiers | Key files: `text_tiers.nika` (`walk_function`, `flow_value`, `put_into_container`, `walked_part`), `check_arguments.nika` (`hands_over` and `lent_args`), `check_core_call_on.nika` (where `call_expected` is set).
   - Fact: Views and text tiers | The checks: the probe matrix plus `nikaia test --both-settings --project tests/compiler --filter push` (39/39 at fb6860b0, 2026-11-28).
