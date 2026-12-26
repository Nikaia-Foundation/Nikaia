1. Three build and `lower-std` cycles cost the most. The second was needed only because a body's last expression takes a path of its own, the third for the `cloned()` fix.
2. I had to look up the four callers of `check_core_literal_by_use`, where the `Some` wrap is decided (`check_widened_slot`), and that the tail is checked separately in `check_function_tail_checks`.
3. Run: the filters `collect`, `optional`, `tail`, `cloned` and `option`, clippy twice, pre-push twice, `test --known`. Wasted: a first `probe.nika --file` round (scratchpad paths refused), one `--bless` without a `.stderr`, and a repeat of the `collect` filter.
4. Have the brief ask for the probe matrix to include each place as `return`, as last expression and as an `if` arm, run on the old binary first. I probed the tail only inside a file whose other errors hid that a plain `BTreeSet[i64]` fails there too, which cost a cycle.
5. What the issue lacked:
   - `broke I7`: the traced cause was not run in its other forms; a result as last expression has its own cause.
   - `rules-gap`: D35 does not say whether an `if` arm counts as the declared place, and the issue did not rule it in or out.
   - `knowledge: Lowering and lower-std | A function's last expression is checked by check_function_tail_checks (check_function.nika), not by the return path, so a by-use rule must be added in both.`
6. Traps:
   - Fact: Probes | `scripts/probe.nika -- --file` refuses a path outside the working directory; run a scratchpad file with `target/fast/nikaia run F.nika`.
   - Fact: Core | `nikaia test --bless` did not create a missing `.stderr` for a refusal test; make the empty file first.
   - Fact: Lowering and lower-std | A walk of a lent `Vec[T?]` hands out `&Option<T>` though its item type says no view; ask `lent_walks`, not the type.
7. Next builder in this area:
   - Fact: Collect by use | `collect_by_use`, `a_collect_into_an_option` and `collect_builds` in `check_numbers2.nika` decide what a `collect()` builds; the `collected_into` fact tells the emitter to leave the `Vec` turbofish off.
   - Fact: Collect by use | Measure with `nikaia test --both-settings --filter collect` in `tests/compiler`: 40 passed (2026-12-23, a6a4ba78).
