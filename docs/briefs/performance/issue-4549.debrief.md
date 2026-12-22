1. **Most time:** the three experiment runs had to be an hour apart, so most of the time went to waiting. Among the turns, two lowering defects (NK1343) cost the most: I reduced each to a probe and then wrote the code another way. Next came the bounds proof that broke when `seed` moved into a struct (NK1302 "comes from outside"). My first test bless also printed real clock offsets, so the test failed when run again.
2. **Looked up:** `std::process::Output` already carries `user_time` and `system_time` (ADR-368, the child's `rusage`); the brief could have said so. I also looked up how to run two tasks at once: `async(detached) fn {...}` plus `.join()`, wrapped in your own fn so NK2127 is not raised. The published ratios are in `full.tsv` and `history.tsv` on `origin/bench-history`.
3. **Checks:** check, fmt, the `bench_game_time_rows` test, `warnings.nika` and `pre-push`, plus dry runs and a 3-round real run, all useful. Wasted: one real `--time` run that `--scope /tmp/...` stopped, and a 240 s `sleep` I should not have used.
4. **Change that would save the most:** the brief should name `process::Output.user_time` and `system_time` and say that `game.nika` paths must be relative to the repository (`fs::Root::Dir(".")`).
5. **What the issue lacked:**
   - `rules-gap`: it does not fix the reference program across runs. The least median moved between programs from run to run, so estimates from different runs did not compare until I added `--reference`.
   - `rules-gap`: it gives no strength for the burst, and the one I chose stayed inside the machine's noise.
   - `knowledge: Measuring | process::run already returns the child's user and system time (ADR-368 D3).`
6. Traps the next builder will meet:
   - `Fact: Core | Moving a value the prover had bounded (a seed range from main) into a struct field loses that range, and index uses that depended on it become NK1302 "comes from outside".`
   - `Fact: Probes | In a let, an if whose arms are a text literal and a String field of a by-value struct parameter is NK1343 (cannot move out of a borrow), and so is destructuring a tuple parameter that holds a String.`
   - `Fact: Probes | Two process::run calls run at once as async(detached) fn tasks calling your own wrapper fn, joined with .join(); calling process::run directly inside async fn raises NK2127.`
   - `Fact: Core | A dry run that prints timestamps must make them up, or the blessed .stdout changes on every run.`
7. For the next builder in this area:
   - `Fact: Benchmarks Game | game.nika --time --samples F --together --pinned --reference V runs 41 rounds of fannkuch-redux in about 30 s; game.nika --estimate F --reference V recomputes the estimates from saved samples (b24e4347, 2026-12-21).`
   - `Fact: Benchmarks Game | On this 4-core VM, 2026-12-21, at 0cd2ee71: pinned fastest-run ratio varied 34‰ between runs and moved 23‰ under a one-core burst; pairs varied 30‰ and moved 36‰; ratio of medians varied 55‰ and moved 35‰; tables in docs/briefs/performance/issue-4549.tables.md.`
   - `Fact: Benchmarks Game | fannkuch-redux's C and Rust entries keep about 3.2 cores busy, so pinning to half the cores moves Nikaia speed's ratio from about 7000 to about 3900 (2026-12-21, run e1).`
