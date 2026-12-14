1. **Most cost.** Tracing the off-by-window positions in yaml's `@stream` tests (about 12 turns). My simple probes passed until I used a parameterised repeated rule. After that, the emitting-action borrow error forced a second build cycle, and the `At` helper rule's 87 M Ir regression forced a re-edit and a recount.
2. **Looked up.** That `grammar::position` subtracts the window `origin`, and that the backend gives every action a `_state` that derefs to `ParseContext`. Also how benches/yaml builds and counts one program, since `bench.nika` only runs the whole table. The issue could have named the two bench binaries and their input paths.
3. **Checks.**
   - Ran: callgrind before and after (needed), the yaml package tests three times, the new test with a fails-before run, two `tests/compiler` yaml tests, clippy twice, pre-push three times.
   - Wasted: the first "after" count with the `At` rule, and the NK1245 probes. The checker already refuses the mixed `if`; yaml only showed rustc's error because the comptime build ran first.
4. **Biggest saving.** builder.md: "a package change runs that package's `nikaia test` on a `git archive HEAD` copy first, so its pre-existing red tests are known."
5. **What the issue lacked.**
   - rules-gap: it did not say that positions in `@stream` steps after the first are window-relative today. yaml's `events_stream` tests show it.
   - knowledge: Measuring | benches/yaml can be counted per program: build `events` or `load` from `target/yaml-bench/<name>/nikaia.toml` with `RUSTFLAGS='-C overflow-checks=off' nikaia build`, then run callgrind on `target/yaml-bench/inputs/large.yaml`.
6. **Traps.**
   - Fact: Probes | A `@stream` position bug shows only past the first step: use a parameterised repeated rule (`First(n) Part(n)*`); `item*` alone stays in one step.
   - Fact: Core | A grammar action helper must not take `input`: an emitting action holds `input.state` (E0502), so read the context through `_state`.
   - Fact: Measuring | A one-`here` helper rule (`rule At -> u32 = p:here -> {…}`) is not inlined: 2.95 M calls cost 87 M Ir on yaml large, so read positions where they are used.
7. **Next builder in this area.**
   - Fact: Measuring | yaml at 4341300d (2026-12-12), checks off: events large 2310.9 M and load large 3923.7 M Ir; at 11936c0e: 2290.5 M and 3786.2 M.
   - Fact: Measuring | At 11936c0e (2026-12-12), the `@stream` UTF-8 check costs 4.4 M Ir via `from_utf8` on the 10 MB large input, against 1.4 M for simdutf8.
