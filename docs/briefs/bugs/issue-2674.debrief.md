1. **Most time:** the single lower-std/build cycle, about 10 minutes waiting in the background. Before it, I spent turns finding how `emit_arg_lent_params`, `named_fn_values` and #2018's `generic_fn_slots` fit together.
2. **Looked up:** the meaning of the codes 0/1/2 in `emit_arg_lent_params`, what `declared_here` means in `check_core_args_other`, and #2018's commit and test, which showed that typed closure parameters would break `std` slots. The brief could have pointed to #2018's commit, since the Found came from that run.
3. **Checks run:** probes of 5 shapes on the old binary (all useful: struct worked, `Vec`/`filter`/`any` failed), the new test against the unfixed binary, one cycle, a `cargo build` for the fixpoint (fresh), 18 tests in both settings, clippy on `nikaia-std` only, pre-push. Wasted: one test run, because `--filter` with `|` matched nothing; the filter takes plain text, one `--filter` per name.
4. **One change:** in builder.md, say that `nikaia test --filter` takes one plain text per flag and no `|` pattern.
5. **The issue:**
   - complete: it had a probe, the expected output, the lambda form that works, a second failing shape and a suspected file and function, and the suspicion was right.
   - knowledge: Lowering and lower-std | `emit_arg_lent_params` codes say how each parameter of a named function value is passed: 1 adds `&`, 2 adds `*`, 0 passes it bare with no closure. Since this run, 3 means a closure that passes it as is, so Rust can convert `&Text` to `&str`.
6. **Traps for the next builder:**
   - Fact: Probes | `nikaia test --filter` matches plain text, so give one `--filter NAME` per test; `a|b` matches nothing.
   - Fact: Lowering and lower-std | A program's `[a, b]` and a `Vec[String]` built with `push` both lower to `List<Text>`, so a `std` method hands its function `&Text`, never `&String`. A closure type written as `&String` does not fit there.
7. **Work area:**
   - Fact: none
   - The area is closures around named function values: `emit_core_args.nika` `emit_arg_value`, lines about 1250-1330, plus `emit_arg_lent_params` and `emit_arg_closure_params`. Nothing was measured.
