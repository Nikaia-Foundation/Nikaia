# stack-limit

What a raised limit of the first thread's stack needs beside it
([ADR-recursion-depth-v1](../../../docs/specification/adr/adr-recursion-depth-v1.md)
D6; ADR-platform-layer-v1, ADR-218). Linux lets the first thread's stack grow up
to the soft `RLIMIT_STACK` of the moment, 8 MiB as programs are started. A
program with a recursion raises it, with a safe call, and two things then go
wrong that this crate puts right:

* **`say_overflow(bytes)`**: Rust notes at the start where the first thread's
  stack ends, and says *has overflowed its stack* for a fault there. The end is
  elsewhere now, so its handler would let the program die of `SIGSEGV` without a
  word. This installs a handler in front of it, which says the same sentence
  and aborts, as Rust does, for a fault of the first thread at its stack pointer;
  every other fault goes on to the handler that was there.
* **`child_has(command, soft)`**: a child inherits the limit, and the C library
  gives its threads stacks of that size. This sets the child's back before the
  program it is runs.

| platform | what it does |
| :--- | :--- |
| Linux, x86-64 and AArch64 | as above |
| Linux, other 64 bits | `child_has` only |
| elsewhere | nothing |

## Every `unsafe`, and why it holds

* **`Command::pre_exec`** runs its closure in the child between `fork` and
  `exec`, where only what a signal handler may do is allowed. The closure makes
  two system calls on a local, takes no lock, allocates nothing and cannot
  panic.
* **`getrlimit`, `setrlimit`** fill in or read a local of the type they ask for.
* **`sigaction`** reads whole `sigaction` values, made from all-zero (a value of
  it, with an empty mask) or answered by `sigaction` itself. The handler is a
  function of the type `SA_SIGINFO` asks for. It runs on the stack Rust gave the
  thread for signals (`SA_ONSTACK`).
* **The handler** does only what a handler may: it reads a `OnceLock` written
  before it was installed (a load, no lock), calls `syscall(SYS_gettid)`, `write`,
  `abort` and `sigaction`, and reads the two structures the kernel hands it, `si_addr`
  and the stack pointer in `ucontext_t`.
* **The `transmute`s** turn the address of the handler that was there into the
  function it is, by the flag it was installed with.
* **`getpid`, `syscall(SYS_gettid)`** take nothing and answer a number.

## How it is checked

Its own workspace, so its lock file and its checks are its own:
`scripts/check-unsafe-crates.sh crates/unsafe/stack-limit`. The test starts
itself again for each case: 8 MiB passed, the end said and `SIGABRT`, another
fault still `SIGSEGV` and unsaid, a thread's overflow still said by Rust, and a
child's limit. Miri has neither signals nor `fork`; under it the crate does
nothing.
