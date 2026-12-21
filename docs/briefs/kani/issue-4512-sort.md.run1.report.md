Result: blocked
Pushed: none
Tests: kani `--exact proofs::waiting_during` unwind 2, 8 GB cap: HEAD plain `cargo kani` Out of memory 1355 s; HEAD + `--max-field-sensitivity-array-size 1024` (the project's Kani mode) OOM 1280 s; no-op sort OOM 762 s; sort guarded by `due.len() > 1` OOM 1428 s; sort replaced by sorted insertion (`binary_search` + `insert`) OOM 1359 s; gate tests not run (nothing committed)
Gate: green
Deviation: nothing committed: the sorted insertion (fn due_in_order(due: &mut Vec<u64>, id: u64) { if let Err(at) = due.binary_search(&id) { due.insert(at, id) } }, called for each woken, timed and io id in pump_due) takes the sort's loops out of the symex but does not reach a verdict, so it was not kept
Found: Kani: CBMC OOM in std's futex Mutex in Waiting::pump_due, `kani::proof #[kani::unwind(2)] fn waiting_during()` from issue #4512, with --max-field-sensitivity-array-size 1024, after the sort in gate.rs pump_due is replaced by a sorted insertion: Out of memory after 1359 s, symex unwinds std::sys::sync::mutex::futex::Mutex::lock_contended 86 times and enters futex_wait/futex_wake_all; expected: a verdict, since the harness is single-threaded and every lock is uncontended. Even a fresh Rc<super::group::Due> (`let line: Rc<Due> = Rc::default(); let mut due = std::mem::take(&mut *held(&line.woken.ids)); due.append(&mut line.io.borrow_mut()); due.sort_unstable(); due.dedup();`) reaches lock_contended and a vector of symbolic length (killed at 400 s); suspected: the Mutex<Vec<u64>> in Arc<Woken> (group.rs Woken/Due, gate.rs held) is read through a pointer CBMC tracks imprecisely, so the futex state and the Vec length are symbolic; settle with a kani probe of a bare Mutex<Vec<u64>>, then the same in an Arc, then in an Rc<Due>; no decision yet whether Woken's ids get a cfg(kani) platform arm (ADR-platform-layer-v1) or another lock
Needs: supervisor decision on the Mutex cost in Woken (Found above), then this issue again with the sorted insertion in Deviation
Changelog: none
Issue: wrong I7: the sort is a symptom, not the whole cause; without --max-field-sensitivity-array-size 1024 (the issue's plain `cargo kani`) even Gate::new then drop runs out of memory (128 s, the vtable drop of Box<dyn Admission> read from RcInner<GateInner> is imprecise), with it SUCCESSFUL in 3 s; with the limit, a no-op or guarded sort still runs out of memory, since due's length is symbolic, and the cost moves to the futex Mutex
Owner: none
Comment: #4512 With the project's field limit 1024, replacing the sort in pump_due with a sorted insertion (binary_search + insert) removes every sort loop from the symex, but waiting_during still runs out of memory at unwind 2 (1359 s) in std's futex Mutex::lock_contended, reached from held(&line.woken.ids); the issue's plain cargo kani also needs --max-field-sensitivity-array-size 1024, or Gate's drop alone explodes
Friction: one 1359 s CBMC run was lost when the session was cut off; each probe of waiting_during costs 13 to 24 minutes before the out-of-memory verdict
Disk freed: scratch copies under /tmp/claude-scratch/issue-4512 deleted; target/nikaia-project-tests 1.4G; / 13G free of 252G
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #4537
