Result: partial
Pushed: local 0f81e4c8e
Tests: new tests/compiler/tests/runtime_parts_a_program_reaches.nika passes (--both-settings) and FAILED on $NIKAIA_OLD; it contracts:: green after std.contracts re-synced; five ledger-printing program tests ok; pre-push green (expectations 834); lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The ledger records the runtime parts a function reaches - `reaches = ["tasks", "timers", "readiness"]`, inferred over the call graph and across packages, every part where a call cannot be seen into (ADR-threads-v3 D9).
Body: Committed item 1 (the fact, ledger column `reaches`, panics.nika). Left: items 2-4. Plan from this run's trace: (a) rt/worker.rs Workers::running starts the I/O threads, which every file op's send reaches; make that start a hook `rt::install_io()` sets, and run an Op inline (perform) when none is installed; (b) rt/mod.rs readiness_outstanding and readiness_drain call readiness::registry() (Poller::new: epoll and eventfd) from Started::drained and pending(): use REGISTRY.get(); (c) Runtime::build opens the io_uring ring (eventfd) for every program: only where install_io ran; (d) pool_for_tasks reaches Pool::start only through a hook `install_pool`, which replaces UserCode::Concurrent in emit_entry.nika entry_point, read from main's `reaches`; (e) crates/nikaia main.rs and the nikaia-std Rust tests use the handle() fallback with no generated main, so they must call rt::start/install_io, or the compiler loses its ring; (f) task/gate.rs descriptors_in_use (opendir) is reached from main's own block budget (block::for_main), which is admission for main itself, and needs its own decision before it can be cut. Measured today: a file reader built with nikaia build imports pthread_create, eventfd, dlsym, opendir, sched_getaffinity (89 undefined); the yaml load program and the reader reach no part by the new column.
Issue: broke I7: the Found named no traced cause; traced here: the always-linked thread start is Workers::running via the file ops' send, not the user pool (Pool::start is reached only from emitted task code), and readiness's poller is reached from the drain
Comment: #3705 the reachability fact landed as the ledger column `reaches` (Part of #3711); the yaml load program reaches no part; the runtime hooks are still to build
Friction: none
Disk freed: scratch targets removed; target/nikaia-project-tests 4.2G, / 8.4G free (79% used), no new cache entry over 100 MB
Supervisor: 2026-12-13: accepted (partial, item 1 built); item (f) decided below on #3711 (main without admission takes the program budget and reads no Load); items 2-4 queued as #3711 run2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
