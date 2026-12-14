1. **What cost the most:** tracing which code calls each import in the `lto` binary. Everything is inlined into `main`, so call paths stop at `main`. I wrote a callers script and a path search over `objdump` call edges, and still had to read the runtime source to name the parts. Two paths I never traced: where rayon's registry comes from, and where `clock_nanosleep` comes from.
2. **What I had to look up:**
   - how `bench.nika` builds `load` (its `nikaia.toml` with opt-level 3, lto, codegen-units 1, and the overflow-checks setting);
   - how to rebuild `small.yaml` from the string literal in `bench.nika`;
   - ADR-303 D3 and ADR-263 D1 on when file I/O runs on the calling thread;
   - `emit_entry.nika` `entry_point`, where the user-pool choice is written.
3. **Checks:** the probe on `develop`, callgrind on both binaries, the import diff, strace, and the Rust twins h1/h2 to estimate the cost per import. Nothing was wasted, apart from building a hello-world project first: it showed no `pthread_create`, so it could not reproduce the gap.
4. **One change that would save the most:** a brief for a measured gap should run its figure first. The Done-when's Ir target needs more than "link only when used", and checking that earlier would have saved the trace.
5. **What the issue lacked:**
   - `broke I7`: "task-block, nikaia_std runtime" was named without a check. The traced cause is `nikaia_std` rt worker, pool and readiness, plus `task/gate.rs` `read_dir`; task-block is not among the callers.
   - `rules-gap`: the decision sets an Ir target. Dropping the imports the program never reaches cannot meet it: they are worth about 15k of the 19.8k gap, and the rest is runtime setup the program does reach.
   - `rules-gap`: the decision leaves the mechanism open (Cargo features or the lowering's choice), and no rule makes a decision issue settle that before it is marked `ready`.
6. **Traps:**
   - Fact: Measuring | In an `lto` program binary every runtime call is inlined into `main`, so trace an import with `objdump -d` call edges to its `@plt`/GOT target, then read the source; `nm` shows no callers.
   - Fact: Measuring | On a small input the dynamic loader costs about 900 Ir per imported symbol (Rust twins, 2026-12-13), so an import gap can be priced before anything is built.
7. **For the next builder in this area:**
   - Fact: Measuring | yaml load small at fd8255fd6 (2026-12-13): 733,454 Ir, against 713,694 for load_saphyr; 90 imports against 62; `NIKAIA_RUNTIME_CONFIG` io-method = "blocking".
   - Fact: Measuring | Under io-method "blocking", load small starts no thread but calls epoll_create1, timerfd_create, eventfd2 and sched_getaffinity (strace, fd8255fd6).
