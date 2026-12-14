Result: done
Pushed: local 5754172d (also bd2c92ca, ed1d85b5)
Body: bd2c92ca checked-text's rayon feature becomes threads: a text over 1 MiB is still checked in chunks cut at character starts (ADR-016 D2), on threads started through pthread_create/pthread_join, with the core count from sched_getaffinity. All three are looked up with dlsym(RTLD_DEFAULT) the first time such a text comes (lazy_threads, OnceLock). A failed lookup or thread start checks that chunk on the calling thread. A failed join aborts. nikaia-std turns on threads instead of rayon. yaml load (bench settings) goes from 84 to 78 undefined dynamic symbols: pthread_create, pthread_attr_init, pthread_attr_setstacksize, pthread_attr_getguardsize, pthread_setname_np and sched_getaffinity are gone, dlsym is added. ed1d85b5 drops checked-text's rayon line from 20 committed nikaia.lock files. 5754172d ADR-threads-v3 D10 (threads-v2 archived, citations moved by adr-rename, lower-std fixpoint, k-nucleotide ledgers).
Tests: new a_program_checking_text_binds_no_thread_start green --both-settings; against HEAD's std (NIKAIA_SYSROOT copy) it gave imports 1/1 and a small text binding pthread_create, so it failed before; checked-text cargo test (no features and all), clippy --all-features, miri --all-features green; it shipped_ledger:: green after re-recording the source hash; pre-push green (expectations 851); spec EXPECTED.txt unchanged; clippy not rerun for the ADR commit (Rust comments only).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The parallel UTF-8 check binds no thread function at program start: a program that checks only small texts imports no pthread_create, and the first text over 1 MiB looks it up (ADR-threads-v3 D10).
Issue: complete
Friction: none
Disk freed: scratch build dirs; target/nikaia-project-tests 4.8G, / 7.0G free; new entries over 100 MB: rlib/df8bcfe6 727 MB, rlib/af187e66 378 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
