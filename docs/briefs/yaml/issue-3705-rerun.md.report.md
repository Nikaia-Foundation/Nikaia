Result: done
Files: crates/nikaia-std/src/rt/mod.rs crates/nikaia-std/src/rt/worker.rs crates/nikaia-std/src/abort.rs tests/compiler/tests/a_program_with_no_task_links_no_thread_start.nika tests/compiler/tests/a_program_with_no_task_links_no_thread_start.stdout
Commit: A program that reads only regular files starts no runtime, links no drain join and reads no launcher variable at start
Body: After #3711 (closed), load.off small still counted 719,045 Ir to saphyr::Yaml's 715,159 (callgrind, both run from one directory, built as bench.nika builds them, HEAD 753bd93d9), 17 extra imports. Three cuts in std's Rust runtime (ADR-threads-v3 D9, ADR-270 D8; platform glue, listed for #557/#125): (1) rt::io::idle takes Option<&Runtime>: an idle regular-file read is decided without building the runtime (config load, worker channel: 3.2k Ir), since a runtime not started has nothing in flight; (2) Workers::drain waits and joins only through WAITING, set by worker::install and the first Workers::beside: a program with neither links no pthread_join/pthread_detach/clock_nanosleep; (3) the panic hook reads NIKAIA_SHOWN when a panic names a place, not at start (std has no set_var, so the value is the same; 1.7k Ir of environment walk). After: 714,707 Ir vs 715,159; pthread_getattr_np (std's stack guard, reads /proc/self/maps) is 97,481 in both, outside it 617,226 vs 617,678. Imports 75 vs saphyr 62; the 14 extra are each reachable by this program: _Unwind_FindEnclosingFunction/_Unwind_GetCFA (error::throwing's Backtrace, a yaml error), memcmp (winnow_grammar ParseError sort), sched_yield/clock_gettime (mpsc reply of a non-regular file read), writev (eprintln on stderr), dlsym (checked-text lazy threads, ADR-threads-v3 D10), __cxa_thread_atexit_impl/pthread_key_* (exec, cleanup and task_block thread-locals, thread::current), exit, isatty, mmap (run).
Fixes: #3705
Tests: a_program_with_no_task_links_no_thread_start extended (calm imports pthread_join 0, clock_nanosleep 0; busy 1, 1): FAILED against HEAD's std (NIKAIA_SYSROOT on a git archive copy: calm pthread_join 1, clock_nanosleep 1), ok after; rt_the_runtime_starts_on_first_need, rt_a_pair_of_reads_answers_the_same_on_either_mechanism, rt_the_blocking_path_reads_what_the_completion_path_reads, rt_the_runtime_config_is_read_and_its_mistakes_named, abort_a_failed_claim_names_its_line_and_its_operands, bytes_a_word_outside_the_buffer_stops, index_an_index_is_converted_and_a_negative_one_is_named ok; panic probe `nikaia run p/boom.nika` prints `p/boom.nika:7: the program stopped: no element here` before and after; cargo build fast, clippy -p nikaia-std -D warnings, rustfmt clean; pre-push: index, fmt, badges, version, expectations (859) green, adr-refs red on HEAD's tests/compiler/tests/a_pausing_catch_handler_reads_the_boxed_error_in_a_pooled_task.nika:4 citing archived ADR-threads-v2 (committed in 16589d748, not this change)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A program that reads only regular files starts no runtime - the read is decided without building it, the drain links its wait and thread join only where an I/O thread or a child wait exists, and the panic hook reads the launcher's file name only on a panic; yaml load on small counts 714,707 Ir to saphyr's 715,159 (ADR-threads-v3 D9).
Issue: complete
Friction: none
Disk freed: scratch std copies and the probe project target (about 1 GB); target/nikaia-project-tests 4.8G, / 9.1G free, no new cache entry over 100 MB
Reviewed: 5d61c613a31a4880ab5d4cabdf0b2dad3b8a24b1ad7b6516b884620310bd73a4
Pushed: local 0a37c6e34b088ec00225d87ca2f49e0c9c2e1aac
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
