1. **What cost the most:** finding where the refusal really comes from. The issue pointed to line 3982 and a "step table". The refusal is in `emit_call_failing_through`, around line 6262, and the shunt table there leaves out `par_iter` walks on purpose. Working out a probe program that compiles also cost several turns: I tried `Problem(...)` (NK1117), an `error X {}` declaration, and `parse_i64` (which returns `i64?`).
2. **What I had to look up:**
   - How a failing element is carried through a pausing fan versus `Par::fold_merged` under `Order::Kept`.
   - The `kept_failure_ends` and `failing_item_receivers` facts.
   - `error::Joined::joined_by` for adding a later failure to the first.
   - How to declare a custom error in a test: `enum` plus `impl Error`.
3. **Checks run:**
   - The new test on `$NIKAIA_OLD`: it failed with the refusal.
   - The new test with `--both-settings`.
   - `--filter par_`: 31 passed.
   - The `lower-std` fixpoint, checked with an md5 of the lowered diff.
   - `cargo fmt`, clippy and pre-push.
   - Wasted: `scripts/probe.nika --file`, which refuses a scratchpad path; probes had to run directly.
4. **One change that would save the most:** let `scripts/probe.nika --file` accept a path in the scratchpad, or say in builder.md that it only takes paths inside the repository.
5. **What the issue lacked:**
   - `wrong I7`: the issue names line 3982 and "no fold entry in the step table". The refusal is in `emit_call_failing_through`, and `fold` is in the shunt table, which leaves out `par_iter` walks on purpose (D26 keeps every failure).
   - `broke I7`: the issue did not mention that the non-pausing `par_iter` fold was refused the same way.
   - `knowledge: Lowering | A par_iter end over failing elements is refused in emit_call_failing_through unless it returns early there; the lambdas are rewritten in emit_core_args through a flag on EmitWalk.`
6. **Traps for the next builder:**
   - `Fact: Core | scripts/probe.nika --file refuses paths outside the repository; write the scratch program in the scratchpad and run target/fast/nikaia run on it directly.`
   - `Fact: Lowering | A custom error in a test is an enum with impl Error { fn message(ref self) -> String }; Problem(...) does not exist (NK1117) and error X {} is not a declaration.`
7. **For the next builder in this area:** `Fact: none`. My brief named no topic section, and I measured no figures.
