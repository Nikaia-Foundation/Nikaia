# stack-return

The memory a deep call took, given back
([ADR-recursion-depth-v1](../../../docs/specification/adr/adr-recursion-depth-v1.md)
D6; ADR-platform-layer-v1, ADR-218). A thread's stack is memory the system
hands out page by page as calls first reach it, and never takes back while the
thread lives. After a recursion of millions of levels a thread that only waits
would keep gigabytes.

`give_back(reached, keep)` is the one function, and it is safe. It asks whether
the page `reached` bytes below the current frame is in memory. If not, no call
of late went that deep, and that question was the whole cost. If it is, every
page below the current frame but the first `keep` bytes goes back to the system
(`madvise`, `MADV_DONTNEED`). The addresses stay the thread's: the next deep
call finds fresh pages of zeros there. Which depth is worth it, and when to
ask, is the caller's to say (`nikaia-std`, `runtime/deep_stack.nika`,
`rt/stack.rs`).

| platform | what it does |
| :--- | :--- |
| Linux, 64 bits | as above |
| elsewhere | nothing, it answers `false` |

## Every `unsafe`, and why it holds

* **`madvise(from, top - from, MADV_DONTNEED)`** throws away what lies in
  `[from, top)`. That is sound where nothing that still counts lies there:
  * the range is inside the calling thread's own stack. Its bounds are the C
    library's (`pthread_getattr_np`), asked once per thread and fixed for the
    thread's life, and the address of a local of this very call lies between
    them; where it does not (a handler on a signal's stack, a coroutine's
    stack), nothing is done;
  * stacks grow downwards on every such machine, and `top` is at least 16 KiB
    below that local. What is live is above: the frames of the callers, this
    frame, and the frames of the calls made here, which take a few hundred
    bytes, with the 128 bytes of red zone x86-64 grants a leaf. A signal
    handler that runs on this stack has ended before this thread goes on;
  * no other thread and no Rust value may refer to a frame that has returned.
    A frame a scoped thread or a `rayon` job borrows from is a live one, above.
* **The thread the program started on** has a stack the kernel makes longer on
  demand, up to a limit that can change, so its bounds are asked again each
  time there is something to give: `/proc/self/maps` names the mapping the
  current frame lies in, `[stack]`, and only addresses of that mapping are given
  back. It never gets shorter, so what was read still holds when `madvise` runs.
  Where the frame lies in another mapping, nothing is done.
* **`mincore(page, 1, &mut held)`** reads nothing of the page and writes one
  byte into a local. `page` is inside the bounds above and aligned to 64 KiB,
  which is a whole page of each size Linux uses on 64 bits. On the first
  thread it may be no stack at all, or no mapping: then the call answers so, or
  the next step finds that it is not the stack's.
* **`getpid`, `syscall(SYS_gettid)`, `pthread_self`** take nothing and answer a number.
* **`zeroed::<pthread_attr_t>()`**: the type is plain data, integers and
  bytes, for which all-zero is a value.
* **`pthread_getattr_np`, `pthread_attr_getstack`, `pthread_attr_destroy`**:
  the thread asked about is the one asking, so it lives; the attribute is a
  local, filled in by the first, read by the second and released once by the
  third; the two results are locals.

What it asks of foreign code: a C function that runs a coroutine on a buffer
*inside* a frame of this same stack, and calls back into Nikaia from it, has
frames below the buffer that this could take. No safe Rust can do that.

## How it is checked

Its own workspace, so its lock file and its checks are its own:
`scripts/check-unsafe-crates.sh crates/unsafe/stack-return`. The tests hold
that the memory goes back, that every live frame keeps its values, and that
nothing happens on a shallow stack and on a signal's stack. Miri cannot make
the calls (they are a contract with the operating system, not a question about
memory): under it the function answers `false`, and no test runs.
