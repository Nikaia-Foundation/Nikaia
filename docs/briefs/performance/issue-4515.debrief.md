1. **Most turns or time:** counts that wandered. The loader count changed with the environment (`ld.sh` and `ldf.sh` gave 278,411 and 277,472 for the same binary), which cost about 6 turns before I counted with `env -i`. The 47 s rebuilds of the scratch project for before/after figures, the Miri check (2 min) and the `game.nika` run cost the most wall time.
2. **Looked up:** how `game.nika` builds a project (its `[build]` table and `RUSTFLAGS`), where the json row lives (it is in `benches/game/json/README.md`, not the game README), and that `rustix` is already a dependency with a raw-syscall `termios` feature. The brief could have named the first two.
3. **Checks:** `readelf`/`objdump` attribution of each import to the function that references it, callgrind A/B of json-small and hello, the Miri check, clippy on `nikaia-std`, `pre-push` and `game.nika -- json-small`. Wasted: the first relocation-by-crate script (relocations turned out not to matter), the partial-RELRO and `-z lazy` builds (two rebuilds, though they rule a path out), and the `cargo check` in `crates/unsafe/task-block`, which rewrote its `Cargo.lock` twice.
4. **One change:** builder.md *Measuring* should say: "count the loader with `env -i` and a binary path of fixed length; the environment changes `__tunables_init` by about 125k instructions".
5. **What the issue lacked:**
   - `wrong I7`: it blamed the relocations; a relative relocation costs about 0.5 instructions, while an import costs about 400–1,400.
   - `rules-gap`: its *Done when* (the loader count no higher than Rust's) required removing imports that only runtime design decisions can remove (`exit`, threads, `Backtrace`).
   - `knowledge: Measuring | which import a binary carries for which function is found by objdump-grepping its GOT slot address`.
6. Traps for the next builder:
   - Fact: Measuring | A loader count under callgrind depends on the environment; compare binaries with `env -i` and the same binary path length, or the difference is noise of hundreds to 125k instructions.
   - Fact: Core | `cargo check` or the Miri script inside `crates/unsafe/task-block` rewrites its `Cargo.lock`; restore that file before committing.
7. For the next builder in this area (performance, start-up cost):
   - Fact: Measuring | Each import a binary takes from libc costs the loader about 400–1,400 instructions at every start; a relative relocation costs about 0.5. Shrink the import list (`readelf --dyn-syms -W BIN | awk '$7=="UND"'`), not the relocations.
   - Fact: Measuring | json-small loader, `env -i`, x86-64-v3 (2026-12-21, local commit 2e23581df): Nikaia 149,250, serde_json 145,812; whole run 395,871 against 395,737; hello release binary 428,254.
   - Fact: Measuring | The imports Nikaia's json-small has over serde_json's (2026-12-21, local commit 2e23581df) are `exit`, `clock_gettime`, `sched_yield`, `pthread_detach`, `_Unwind_GetCFA` and `_Unwind_FindEnclosingFunction`, all from Rust's `std` as the runtime uses it.
