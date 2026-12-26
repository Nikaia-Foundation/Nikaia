1. **Most time:** the build cycle (old `lower-std`, build, new `lower-std`), about 10 minutes of waiting. After that, finding where an arm part moves: grepping for `"ref "` led nowhere, and reading `check_core_flow_arm` found it.
2. **Looked up:**
   - `check_core_flow_subject_taken` (which marks a matched value as taken) and the `dotted_path` / `hands_over_path` helpers.
   - That a `.stderr` test needs an empty `.stderr` file to exist before `--bless` writes it.
   - That `scripts/probe.nika --file` takes only a path below the working directory, so a scratchpad file is refused.
3. **Checks:**
   - Run: the probe on the old and new binary, both tests with `--both-settings`, a fails-before run on `$NIKAIA_OLD`, `--filter match` (74 programs), the tests that pin the hand-over message, `it tuple_let::`, the `lower-std` fixpoint, pre-push.
   - Wasted: my first probe through `probe.nika --file` (path refused) and the first `--bless` (wrote no `.stderr`).
4. **One change:** the brief could say "a refusal test: `touch NAME.stderr`, then `nikaia test --filter NAME --bless` in `tests/compiler`".
5. **What the issue lacked:**
   - `wrong I7`: it suspected `check_core_flow_frame`; the cause was `check_core_flow_arm`, which calls `check_core_flow_subject_taken` only for a plain-variable subject.
   - `knowledge: Core` | `let node = stmt.node` followed by `out.push(stmt)` already gives NK2105, which settles that the expected output is a checker refusal rather than lending the part.
6. Facts for the next builder:
   - `Fact: Core | nikaia test --bless writes a .stderr only where one exists, so a new refusal test starts with an empty NAME.stderr.`
   - `Fact: Probes | scripts/probe.nika --file refuses a path outside the working directory; run target/fast/nikaia run F.nika from the scratchpad instead.`
   - `Fact: Lowering and lower-std | a match arm's ownership of its subject is decided in check_core_flow.nika check_core_flow_arm and check_core_flow_subject_taken, and since #3325 a field subject is handed over by its dotted path.`
7. `Fact: none`
