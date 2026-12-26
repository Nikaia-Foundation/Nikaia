1. **Cost:** waiting on machine time. The first `lower-std` with the old binary took 3m19s, and the build, second `lower-std` and about 70 probe programs run one by one overran the 600 s foreground limit. So did clippy plus pre-push (its `expectations` step ran 1252 tests).
2. **Looked up:** where a call's name is resolved for the text tiers and buffers (`written_callee` in `keep.nika`), how `f[T](x)` flows through the checker (`check_core_call_filled`), and how the emitter turns a checker type into a written one (`emit_type_read`).
3. **Checks:** build, `lower-std` to its fixpoint, `test --known`, five `--both-settings` filters, 292 `it` tests, clippy, fmt, `unproved --check` and pre-push, all green. Wasted: the first `lower-std` (refused with NK1185), clippy run twice because `head` hid its result, and 11 probes rerun because a shared helper function was itself refused.
4. **One change:** have `builder.md` say to run the build, `lower-std` and probe matrix as one background script, with each probe beside its form without brackets. That comparison settled the expected result of almost every shape.
5. **Issue:**
   - `broke I7`: the Found names only the literal, but a name, field, cut, list, tuple, optional and second argument failed from the same cause.
   - `knowledge: Lowering and lower-std | written_callee in keep.nika names a call for both the text tiers and the buffer walk, so a call form it does not know is skipped by both.`
   - My report says `Issue: complete`, which misses the I7 point.
6. **Traps:**
   - `Fact: Lowering and lower-std | A String in the checker may be &'static str, &str or Text below, so a type spelled out in generated Rust must leave text an argument decides as _.`
   - `Fact: Lowering and lower-std | Write _ only for the text inside a type, never the whole type, or an integer literal beside it loses its i64.`
   - `Fact: Every run | nikaia fmt on keep.nika reindents old if heads, so keep only your own hunks.`
7. **Next in this area:**
   - `Fact: Calls with types in brackets | Key files: check_core_call.nika (check_core_call_filled), emit_core_args.nika (emit_call_types_written), keep.nika (written_callee), sharing.nika (filled_callee).`
   - `Fact: Calls with types in brackets | Arguments are not checked against the types the brackets name: made[i64, String](3) is still NK1343 (2026-12-26, d8e58f1d).`
   - `Fact: Calls with types in brackets | Test with nikaia test --both-settings --filter brackets in tests/compiler: 13 passed (2026-12-26, d8e58f1d).`
