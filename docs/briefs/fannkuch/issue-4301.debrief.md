1. **Most time:** my own edit command contained `cat > FILE 2>/dev/null` with no input, which waited on stdin for about 10 minutes until I killed it. After that, the build cycle (about 12 min) and the callgrind counts were the long waits.
2. **Looked up:** how `game.nika` counts (totals over units, its build manifest), and where list literals pass the declared type to their items (`check_core_list_literal` against `check_core_list_repeat`). A ready "count by hand at x86-64" script in the brief would have saved writing my own.
3. **Checks:** bounds report (`check --bounds`), new test both settings, 34 touched simd tests, `bench_game_tsv`, pre-push, clippy, `game.nika -- fannkuch-redux` and callgrind `--dump-instr`. Wasted: the first count run (refused at build by NK1245 before counting), the `nikaia test --skip` run (printed nothing), and recounting the unsafe program twice.
4. **One change:** an issue that quotes a target figure should also re-count its reference on the current HEAD, or say "re-count the reference first". The 76.0 no longer held for either program.
5. **What the issue lacked:**
   - `wrong I5`: the v3 target 76.0 was from 4d56137e6; the unsafe program counts 77.0 at 6976ecd80.
   - `broke I7`: the x86-64 cost was not marked as suspected. It is `fannkuch_bytes`'s `flip[k]` on an `Array`, which #4299's rule does not cover.
   - `knowledge: Measuring | game.nika's per-unit figure is total Ir (startup included) over units, rounded to one decimal.`
6. **Traps:**
   - `Fact: Core | A repeated list of vectors, [simd::splat(0); N], drew NK1245 at build while check --bounds passed it; fixed in e9fd94f7.`
   - `Fact: Tests and the gate | nikaia test has no --skip flag; with one, the run printed nothing.`
   - `Fact: Core | A bare cat > FILE with no input in a tool command waits on stdin until the timeout.`
7. **Next builder in this area:**
   - `Fact: Benchmarks Game | fannkuch-redux speed.nika at n 10 (2026-12-20, 6976ecd80+ffef6faf): x86-64-v3 77.0 instructions / 1.654 mispredicts a permutation, x86-64 181.5 against the 174.2 plain-Rust control, 987 tokens.`
   - `Fact: Benchmarks Game | The x86-64 excess is the check of flip[k] in fannkuch_bytes (cmp dil,0x10; jae), 12.2 instructions a permutation; an element bound for a byte Array that only moves its own items would remove it (filed as a Found, no decision yet).`
   - `Fact: Benchmarks Game | To count by hand: game.nika's manifest, RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=CPU, NIKAIA_RUNTIME_CONFIG pointing at io-method blocking, valgrind --tool=callgrind --branch-sim=yes BIN 10, then total Ir / 3628800.`
