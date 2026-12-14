1. **Most time:** the build-and-measure cycle, which I ran six times (base, v1 to v5). Each build took 3 to 4 minutes, plus the package tests at about 6 to 10 minutes per run. Two versions failed for reasons I could only see by building them: v2 changed an error message (an extra `"\n"`), and v3's optional cost a second space-count per line break. Setting up an instruction-level profile also took several turns: no debug info, so I matched callgrind `--dump-instr` against objdump.
2. **Looked up:**
   - how `bench.nika` builds and counts (no "build only" mode, so I wrote my own scripts);
   - the winnow-grammar first-byte rules (`first_bytes.rs`) and the fast pass versus the diagnosing pass (`rt::first_byte`, `E::RECORDING`);
   - that the 426 M figure is saphyr's own cost for that function, not its inclusive cost;
   - how the `justified` list in `bounds.nika` works;
   - that a `text::Pos` takes no arithmetic.
3. **Checks:**
   - Useful: callgrind A/B on every input, per-file output comparison on the suite, the message-printing program, the package tests, `pre-push`, and the work log.
   - Wasted: the `-g` debug build (no debug sections came out) and the v3 build.
4. **One change:** `bench.nika` should get a `--build-only DIR` mode (events and load against a given yaml path) and a `--count PROG INPUT` mode. These are the scripts I had to write myself.
5. **What the issue lacked:**
   - `wrong I7`: the larger cost was the word arm, which has no first byte and was tried after every word; the twice-read indentation was the smaller part.
   - `broke I5`: the 426 M target compares saphyr's own cost with `Plain`'s inclusive cost, and the issue does not say so.
   - `rules-gap`: a "before e088672cc" baseline no longer means anything once the grammar has moved on.
   - `knowledge: Measuring | an alternative's failure is merged into "expected one of", but a failure under `*` or `?` is dropped, so a cheaper grammar can change error messages.`
6. Fact: Measuring | winnow-grammar skips an arm whose first byte does not stand only in the fast pass, and an arm that begins with `x:any if(..)` has no first byte, so it is tried at every position.
   Fact: Measuring | The engine inlines grammar arms into `parse_<Rule>_inner`, so the cost of one arm comes from `callgrind --dump-instr=yes` plus objdump, or from making the arm its own rule.
   Fact: Measuring | A bench built with `nikaia build` and `-g` in RUSTFLAGS still had no `.debug` sections (2026-12-14).
7. Fact: yaml perf | `benches/yaml/README.md` keeps the figures; build `benches/yaml/{events,load}` against a copy of `packages/yaml` with `RUSTFLAGS='-C overflow-checks=off'` and the `[build.x86_64-linux]` table from `bench.nika`, then count with `valgrind --tool=callgrind`.
   Fact: yaml perf | At bf796b19f (2026-12-14): events large 2,063.5 M, deep 58.63 M; load large 3,551.9 M; `Plain` on large 418.6 M inclusive; saphyr's `fetch_plain_scalar` 425.7 M own, 896.0 M inclusive.
   Fact: yaml perf | At bf796b19f (2026-12-14), `PlainRun` on large costs 153.1 M for 920,048 calls, of which the scan is 66.1 M; its re-read of the character that ends a word is the next thing to cut.
