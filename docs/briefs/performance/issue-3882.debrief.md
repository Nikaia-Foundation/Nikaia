1. **Most cost:** build cycles in the wrong order. The first `lower-std` used `$NIKAIA_OLD`, which undid the std lowering (`task.rs`) that the new keeps rule had written, so the build broke. Also, the refused json dependency made `lower-std` write no file at all, so I had to set json aside for each first `lower-std`. That came to 5 cycles of about 10 minutes each. After that, the tiers search for the `pub fn` refusal, which a probe showed was not fixed.
2. **Looked up:** ADR-text-positions-v3 (D3, D4, D6), the `push_between` precedent in yaml (#2453), and `keep_receiver` and `keeps_owner_of` in `keeps.nika`. Also the `arm_uses` rule in `decide_tiers` (`text_tiers.nika`), and the `keeps = ["load"]` line of `Admission::decide` in `std.contracts`. The issue could have named yaml's `push_between` as the model for the fix.
3. **Checks:**
   - Useful: callgrind repro, scratch probes per shape, the new test with both settings, the 35 `impl Admission` tests, pre-push with expectations, clippy.
   - Wasted: one full cycle for the tiers change, which a probe showed was not fixed, and a `$NIKAIA_OLD fmt` run that reformatted the whole of `text_tiers.nika`.
4. **Change that would have saved most:** builder.md should say that once a new binary has lowered std differently, the next cycle starts its first `lower-std` with `target/fast/nikaia`, not `$NIKAIA_OLD`. It should also say that a refused package dependency makes `lower-std` write nothing.
5. **What the issue lacked:**
   - `rules-gap`: the fix path (a json `Reader` holding text and cutting at positions) was never probed against the compiler, and two defects block it.
   - `knowledge: Lowering and lower-std | a refusal in a std dependency (packages/json) makes lower-std write no lowered file at all, the compiler's included.`
6. **Facts for the next builder:**
   - `Fact: Lowering and lower-std | a keeps-rule change can change how std's own trait methods lower (Admission::decide took &Load) while user impls follow std.contracts; run the tests that implement std traits (grep "impl Admission").`
   - `Fact: Core | $NIKAIA_OLD fmt reformats some compiler files (text_tiers.nika) differently from HEAD's style; format with target/fast/nikaia or not at all.`
   - `Fact: Probes | keeps_receiver had treated a method on a parameter's field as any method of that name, until a10d6461.`
7. **Performance (json):**
   - `Fact: Performance | json-small = 552,589 Ir (2026-12-15, game-bench binary built that day): NIKAIA_RUNTIME_CONFIG=target/game-bench/io-blocking.toml valgrind --tool=callgrind target/game-bench/bin/json-small-safe.x86-64-v3 < target/game-bench/out/json-small.input; the io-blocking.toml file was missing and the run still finished.`
   - `Fact: Performance | of that figure, Utf8Chunks::next is 6,526, Text::from_utf8_lossy 2,847 and String::from_utf8_lossy 2,516, all from cut in packages/json/src/main.nika (2026-12-15, the same binary).`
