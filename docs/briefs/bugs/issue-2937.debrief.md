1. **What cost the most:** finding a Rust shape that rustc accepts. Nikaia's run cache has no cargo layout I could rebuild by hand, so I wrote a pure-Rust reproduction (`rustc --crate-type lib`, no `nikaia_std`) and tried about 9 shapes. Once that reproduction existed, each try took seconds.
2. **What I looked up:**
   - How the emitter writes a name as `*name`: `scope.changed` in `emit_core_leaves.nika`.
   - That `world.words.intern_string` gives back a `Symbol` for an existing name.
   - That `changing_lambdas` kept only the first changed binding.

   A pointer to #2669's commit and to its test would have shown me the `owns` path in `emit_arg_future` straight away.
3. **Checks:**
   - Run: the probe on HEAD, the new test on `$NIKAIA_OLD` (the fails-before run), one build cycle plus a fixpoint rebuild, 5 test filters with `--both-settings`, and `pre-push`.
   - Wasted: one `tail --pid` wait. It returned at once and broke the "never poll" rule.
   - Partly redundant: the fixpoint rebuild. The md5 check showed the second `lower-std` had changed nothing.
4. **Change to the brief or builder.md:** add a line to `builder.md`: "an NK1343 rustc refusal is reproduced first as a std-only `rustc --edition 2024 --crate-type lib` file, with an assert-Send helper or a `Pin<Box<dyn Future + Send>>` coercion where a Send bound matters". That turns shape search into seconds per try.
5. **What the issue lacked:**
   - `wrong I7`: the suspicion was accurate (`emit_arg_future`), but the cause is wider than the issue says. rustc refuses *any* reference capture (even a sync closure returning `ready`) across the await of `&mut impl AsyncFnMut` inside a `Send`-boxed future. So the fix had to hold no reference at all.
   - `rules-gap`: the issue listed the Rust shapes tried without the generated Rust or a standalone reproduction file.
   - `knowledge: Lowering and lower-std | A run lambda's changed captures were recorded only one by one (first name in changing_lambdas); all of them are now in changed_captures.`
6. **Traps for the next builder:**
   - `Fact: Lowering and lower-std | rustc's "Send not general enough" for a closure inside a Send-boxed async future is triggered by any reference the closure holds; a lifetime-free capture (owned clone, or AtomicPtr for a changed one, as emit_arg_future does since #2937) avoids it.`
   - `Fact: Probes | A rustc lowering refusal reproduces without nikaia_std as a plain rustc --edition 2024 --crate-type lib file, which tries a Rust shape in about a second.`
7. `Fact: none`
