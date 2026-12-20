1. **What cost the most.** Finding which Rust shape rustc accepts. I wrote several plain-rustc experiments (base*.rs) before I saw that two changes are needed together: an `async move` closure over a clone of the `Kept`, and boxing the call's future as `SendBoxedIn`. Each change alone still failed.
2. **What I had to look up.** `nikaia_std::func`, to see `Kept`, `SendBoxedIn` and the manual `Clone`. Also `emit_boxed_future_in`, the fact `kept_args_run_async`, and where the function-call and method-call paths box a pausing call's future in emit_core_calls.nika. The brief could have named those files and functions.
3. **Checks.**
   - Run: the probe on `$NIKAIA_OLD`; the rustc experiments; one build cycle plus a fixpoint rebuild; the three new tests with `--both-settings`; the filters kept, pausing, function_type and fn_value; pre-push.
   - Wasted: the first probes with the stale target/fast/nikaia, and the boxing-only rustc attempts.
4. **One change.** Before the first probe, builder.md should check that target/fast/nikaia is current (compare it with HEAD, or use `$NIKAIA_OLD`).
5. **What the issue lacked.**
   - `knowledge: Lowering | at user-parallelism=yes rustc cannot prove Send for an async-closure future passed to a generic AsyncFnMut parameter when the closure captures anything with a region (a borrow, or a dyn object lifetime such as Kept<dyn Fn>)`
   - `wrong I7`: the suspected cause, emit_core_args' pausing path, was only half the fix. The call's future in emit_core_calls also has to be boxed.
6. **Traps the next builder will meet.**
   - `Fact: Core | target/fast/nikaia can be older than HEAD; probe with $NIKAIA_OLD (target/bins/<sha>/nikaia) until the first build.`
   - `Fact: Lowering | the Send-safe shape for a kept fn passed as code at yes is Box::pin(call(&mut { let k = (ARG).clone(); async move |a| (*k)(a).await })) as SendBoxedIn<'_, _>, and both halves are needed.`
7. `Fact: none`
