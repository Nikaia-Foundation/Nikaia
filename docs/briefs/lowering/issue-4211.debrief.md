1. **Most turns and time:** trying to profile `lower-std`. Callgrind ran for 1 h, collected nothing and never reached `emit_sums` (the panics ledger alone took 2821 s under valgrind). gdb SIGSTOP sampling gave only 2 samples per run. An env-gated drop-guard timer in a scratch build is what finally measured it.
2. **Looked up that the brief could have handed me:** the call path from the check host to the comptime run (`check/host.rs` `compute_comptime` → `comptime_run::compute` → `ComputeHost` → `comptime_tree.nika` `comptime_value_computed`). Also how to force a value miss on purpose: append an unreached fn to the file, since the value key prints every file.
3. **Checks:**
   - Useful: the strace run, the instrumented timing, the clean old/new pairs, the new test in both settings, 3 related comptime tests, the `comptime_run::` unit tests, clippy, fmt, pre-push.
   - Wasted: callgrind and gdb. Two timing pairs ran during clippy and pre-push and their figures were unusable. The `--lib comptime_run::` unit tests ran 0 tests.
4. **Change that would have saved the most:** a builder-facts line saying not to profile `lower-std` with valgrind or gdb, and to time one file's check under `NIKAIA_LOWER_TIMES=1` with an env-gated timer instead.
5. **What the issue lacked:**
   - `wrong I7`: the per-binding rustc run costs about 0.4 s, and nothing when cached; the real cost was the two digests over the whole program, made again for every value.
   - `broke I5`: the issue gave no command to reproduce a forced value miss.
   - `knowledge: Core | ComputeHost is made once per comptime value, so anything it caches lasts for one value only.`
6. **Traps the next builder will meet:**
   - `Fact: Core | callgrind or gdb sampling on a lower-std never reaches a late file in an hour; time one file's check with NIKAIA_LOWER_TIMES=1 on a lower-std --sysroot copy instead.`
   - `Fact: Core | a timing taken while clippy or another build runs is off by up to 2x; time old and new back to back with nothing else running.`
7. **For the next builder in this area (comptime cost):**
   - `Fact: Comptime cost | files: crates/nikaia/src/comptime_run.rs (compute, ComputeHost, value_key, ProgramKeys), comptime_tree.nika comptime_value_computed.`
   - `Fact: Comptime cost | measure: append an unreached fn to emit_sums.nika in a copy, then NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=x nikaia lower-std --sysroot COPY/crates, and read "check emit_sums".`
   - `Fact: Comptime cost | 2026-12-20, warm lower-std with the values forced to miss: check emit_sums 6.16/5.73 s on 438922f99, 3.52/3.53 s on 5f981b57; what is left per value is drop_readers (1.09 s over 8 values) and derived (0.58 s).`
