1. **Most time:** the `lower-std` and build cycle, then reading pre-push output. Its NK1308 warnings on the scripts came before the summary, so it took two extra runs to find the red check. Writing the probe with `io::read_line()?` also cost one run, since the issue's form fails to check in `main`.
2. **Looked up:** ADR-raw-sinks-1 D2 item 2, which lists the float. The commit for #2633 (`raw_sink_few_words`, `worded` in `check_core_stmt_let`). That test's harness, which I copied. The issue could have pointed at the #2633 commit and its test as the pattern to extend.
3. **Checks:** the new test on `$NIKAIA_OLD` (fails before) and the new build, both settings. The #2633 test. The `lower-std` fixpoint. `cargo fmt --check`. Pre-push, run three times only to read its summary. Two of those three were wasted.
4. **Biggest saving:** builder.md could say to run pre-push as `... | grep -E ' (green|red|skipped)$' -A4`. The script's own NK1308 warnings bury the summary.
5. **Issue:**
   - `wrong I5`: the probe's `let name = io::read_line()?` draws an error at check time inside `main`; `?? ""` works.
   - `rules-gap`: the issue could have named the sibling fix (the #2633 commit) and its test as the template.
   - `knowledge: Core | ADR-raw-sinks-1 D2 item 2 lists the types that prove a raw-sink part: whole number, float, bool and enum.`
6. **Traps:**
   - `Fact: Core | pre-push prints the scripts' own NK1308 warnings before its check summary, so grep for ' (green|red)$' to find the red check.`
   - `Fact: Core | On 2026-11-29 (HEAD 406d9c507), pre-push adr-refs was red on develop from three tests/compiler/tests/async_*.nika files that cite the archived ADR-async-v6.`
7. **Work area (raw sinks):**
   - `Fact: Raw sinks | A part's type is proved safe in raw_sink_few_words (prover_walk.nika) and, for a let without a written type, through whole_lets (check_core_stmt_let); a new safe type needs both.`
   - `Fact: Raw sinks | Raw-sink tests write a scratch package that depends on packages/db and run nikaia check on it (a_bool_or_a_fieldless_enum_part_proves_db_raw.nika, a_float_part_proves_db_raw.nika); copy that harness.`
