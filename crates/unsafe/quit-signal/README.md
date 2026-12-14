# quit-signal

The platform half of a program's **view of its tasks**
([ADR-tasks-view-v1](../../../docs/specification/adr/adr-tasks-view-v1.md)
D4, D6; ADR-platform-layer-v1): one platform call and its error mapping, no
decision in it. What the dump holds and where it goes is `nikaia-std`'s
(`task_view.rs`, `runtime/task_view.nika`).

* `Quit::install()` installs a `SIGQUIT` handler that writes one byte to a
  pipe, and hands back the pipe's reading end; `Quit::wait()` blocks until a
  signal arrived. The handler does nothing else: `write` is
  async-signal-safe, and a full pipe drops the byte (a dump is pending
  anyway).
* `Slot<T>`: an atomic slot holding an `Option<&'static T>`, stored and
  loaded with relaxed atomics, so a task writes where it waits without a
  lock and the dump thread reads it (D3).

| platform | how |
| :--- | :--- |
| unix | `pipe`, `fcntl(O_NONBLOCK)` on the writing end, `sigaction(SIGQUIT, SA_RESTART)` |
| Windows | `SetConsoleCtrlHandler`: a handler that takes `CTRL_BREAK_EVENT` only and wakes `wait` through a condition variable (Windows runs it on a thread of its own, not in a signal's context) |
| elsewhere | not yet: `install` answers `Unsupported` |

## Every `unsafe`, and why it holds

* `Slot::get`: `ptr.as_ref()` on a pointer that only `Slot::set` stored, from
  a `&'static T`; `T: Sync`, so a shared reference from another thread is
  sound, and a `'static` referent never dies.
* `install`: `libc::pipe` with a two-element array; `libc::fcntl` on the
  descriptor it gave; `libc::sigaction` with a zeroed `sigaction` whose
  handler is `on_quit`, an `extern "C" fn(c_int)`, and an empty mask.
* `on_quit`: `libc::write` of one byte from a local to the descriptor
  `install` stored before the handler was installed; the error number is
  saved and restored around it, as a handler must.
* `install` on Windows: `SetConsoleCtrlHandler(Some(on_break), 1)`, whose
  handler has the `PHANDLER_ROUTINE` signature and lives for the whole
  program.
* `Quit::wait`: `libc::read` of one byte into a local, from the descriptor
  `install` made, which is never closed.
