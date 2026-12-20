1. **Most time:** the pre-push run. The first one was cut off when the session ended, so it ran twice. Its `expectations` step then ran all 980 tests with stops (.stderr/.stops) for a change to the std runtime alone. After that, finding the issue's probe, which was only in the #3511 commit message.
2. **Looked up:** the probe program, which I rebuilt from `a_pausing_par_iter_step_polls_the_tasks_that_are_due.nika` with limit 64 and n=20000. Also: how to build and callgrind a scratch project (`nikaia build`, binary in `target/nikaia/bin/`), `fs::Root::Anywhere` for reading `/proc`, and what `Adaptive` keeps between asks.
3. **Checks run:** callgrind before/after; a fails-before run, swapping in HEAD's gate.rs for one build; the touched tests (admission, par_iter, strateg, adaptive); clippy on nikaia-std; pre-push. Wasted: `cargo test --lib task::gate::` ran 0 tests (there are none), and most of `expectations` (978 tests unrelated to the runtime).
4. **One change:** put the Found's probe program itself, whole, in the issue or brief, with the command that builds and measures it.
5. **What the issue lacked:**
   - `broke I5`: the probe is not in the Found, only "n=20000 limit 64".
   - `wrong I7`: the Found names only the descriptor count, but `/proc/self/limits` and the cgroup/meminfo memory figure were read at every start too, at the same cost.
   - `rules-gap`: the supervisor's "count the descriptors the runtime opens and closes" has no hook to build on; the runtime has no one place that opens and closes descriptors.
6. **Traps:**
   - Fact: Core | `pre-push`'s `expectations` step runs every `.stderr`/`.stops` test for any staged `crates/nikaia-std` change too (about 25 minutes); start it in the background.
   - Fact: Probes | A runtime cost probe is a scratch project built with `$NIKAIA_OLD build` (binary in `target/nikaia/bin/`); it builds against the working tree's std, so a std change is measured without `lower-std`.
   - Fact: Probes | A process's own `read` count is `syscr:` in `/proc/self/io`, read with `fs::read_to_string("/proc/self/io", fs::Root::Anywhere)`; it makes a fails-before test of system work that needs no timing.
7. **For the next builder in this area (admission cost):**
   - Fact: Admission cost | The files are `crates/nikaia-std/src/task/gate.rs` (`load_of`, `kept`, `READ_EVERY`, `room_in`, `Admitting::start`) and `par.rs` (`fanned`).
   - Fact: Admission cost | Measure with `valgrind --tool=callgrind` and `callgrind_annotate --inclusive=yes`, reading `Admitting>::start` divided by the number of starts.
   - Fact: Admission cost | 2026-12-20 on HEAD 969b5a6a4, probe of n=20000, limit 64, dev build: total 1,232M Ir before and 198.6M after commit 6bdfb8563; `Admitting::start` is 380 Ir per start, of which `GateState::load` (`Instant::now`) is 196.
