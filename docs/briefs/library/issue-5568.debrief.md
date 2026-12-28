1. **Most time:** six `lower-std` and build cycles of 4 to 9 minutes each. One was wasted: I edited `check_core_call.nika` without running `$NIKAIA_OLD lower-std` first, and NK2105 stopped it. The others came from shapes found late (a loop's view, a list element, `collect()` into a `C[T]?`). The broad test run took about 20 minutes.
2. **Looked up:** where an argument is held to its type (`check_arguments`, `check_core_argument_to_code_fits`, `check_widened_slot`), and how the emitter lends a wrapped argument (`nullable_args`, `lent_args`, `some_tails`).
3. **Checks:** probes old against new, `tests/compiler` filters, `--both-settings`, clippy, `unproved`, warnings, pre-push. Wasted: 23 filters matched 2357 tests, close to the full suite I should not run; one 10-minute wait hung on a `pgrep` that matched itself. The narrower first filter had already found the only real regression.
4. **One change:** have builder.md require the probe matrix to cross each value with its source (literal, name, field, element, loop view, choice, `collect()`) and with lent or kept, before the first build.
5. **Issue:**
   - `knowledge: Lowering and lower-std | A generic parameter the callee lends lowers to &T, so a value wrapped for it needs lent_args as well as nullable_args.`
   - `rules-gap`: the declared twin (`"x"` at an `i64?` parameter or field) failed too, and the issue presents the declared parameter as the working reference.
6. **Traps:**
   - Fact: Lowering and lower-std | Every wrap into a `T?` passes `check_widened_slot` (`check_overflow.nika`); a `null` from it leaves the refusal to the calling slot.
   - Fact: Lowering and lower-std | An arm of a choice gets its `Some` through `some_at_the_tails`; an entry in `nullable_args` for the arm is not written out.
   - Fact: Core | Count what a `--filter` set matches before running it: words like `call`, `field` and `refus` together match 2357 tests, about 20 minutes (2026-12-26, issue-5568).
   - Fact: Core | A `pgrep -f PATTERN` inside a `bash -c` matches its own command line, so a wait loop on it never ends; wait on a saved PID.
7. **Next builder, same area:**
   - Fact: Calls with types in brackets | `check_core_call_filled` reads the brackets, `check_core_call_brackets_fit` holds the arguments to them, `emit_call_types_written` writes them (1effda66, 2026-12-26).
   - Fact: Calls with types in brackets | Still open on 1effda66 (2026-12-26): a lambda where the brackets name a function type (NK1343) and `f32` in brackets (NK1117).
