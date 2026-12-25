1. **Cost:** the `lower-std`/build cycles: two stopped on slips in my `.nika`, one I killed because `fmt` had re-indented old lines, and three ran through. The third was needed because my NK1103 extension refused a working program (`task::Crashed { .. }` over a full block).
2. **Looked up:** where fields are known (`fields_of`, `self.structs`, `world.own.types`, `world.library.types`), which code each mistake gets (NK1107, NK1110, NK1172, NK1234), and what a task handle's error set holds (ADR-async-v7 D40, ADR-357 D1).
3. **Checks:** probes on old and new binary, 399 `tests/compiler` programs, `it` modules, `--std`, specification, clippy, and pre-push with `expectations` twice. Wasted: the first pre-push and 399-program run, both before the narrowing. After it I did not rerun `--std`, the specification test or six of the `it` modules.
4. **One change:** builder.md should say that a new refusal first runs the `.stdout` programs using that form, since `expectations` runs only tests with a `.stderr` or `.stops`; that is how the working program slipped past it.
5. **Issue:**
   - `wrong I7`: the suspected cause named only library types without declared fields, but no type's pattern fields were checked.
   - `broke I7`: the other forms of the cause (own struct, variant, list, `T?`) were not run.
   - `knowledge: Core | NK1107 is the code for a field a type does not have, in a read, a literal, a with and now a struct pattern.`
6. **Traps:**
   - Fact: Core | `nikaia test --bless` writes a `.stderr` only where the file already exists, so create it empty first or use `--bless-stderr`.
   - Fact: Core | Stop your own cycle by its pid, never `pkill -f "nikaia lower-std"`, which also matches the driver's check in `target/check-tree`.
   - Fact: Core | A wait loop on `pgrep -f WORD` matches its own shell and never ends; wait on a pid with `kill -0`.
   - Fact: Lowering and lower-std | A `String` parameter put into a returned struct is kept, so the caller's next use is NK2105; declare it `ref String` and clone it.
7. **Same area:**
   - Fact: Patterns | A `match` arm's pattern is checked from `check_core_flow_arm`: fields in `check_patterns.nika`, variants in `check_members.nika`, another type in `check_kinds.nika`, boxes in `check_boxes.nika`.
   - Fact: Patterns | `task::Crashed { .. }` matches a `task::OverBudget` at run time although the handle's set lists only `OverBudget` (`a_task_over_its_block_crashes`, 2026-12-25, run of #3943).
