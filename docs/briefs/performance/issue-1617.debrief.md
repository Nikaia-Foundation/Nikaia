1. **Most time:** Rust entry 7 under callgrind with its two threads. They spin-wait on each other, and I let it run 10 minutes before killing it. After that, the plain-Rust control and the `Text::push` probes, which did not reproduce the cost (about 6 turns).
2. **Looked up:** how a top-level constant is written (`const` does not parse; `immutable` at item level "isn't built yet", so I bound the sequence inside `main`). The byte forms: `Bytes(vec)`, `'a' as u8`, no `b'c'`. Where print writes (std's line-buffered stdout). The fastest Rust entry's number and its crates (num_cpus, spin). The brief could have named the entry and its dependencies.
3. **Checks:** the new test before and after the fix, the 3 `.repeat()` programs, `it` overflow:: and literals::, the `lower-std` fixpoint, clippy, fmt, pre-push twice, and `game.nika -- fasta`. Wasted: the first threaded harness run (10 min) and the two push probes.
4. **One change:** #1611's rules should say that a threaded entry whose threads spin-wait is counted on one thread (`taskset -c 0`), because under callgrind the threaded run never ends.
5. **What the issue lacked:**
   - `broke I4`: no input size or unit for fasta's row.
   - `rules-gap`: no warning that Rust entry 7 spin-locks its threads, nor which crates it needs (num_cpus, spin).
   - `wrong I2`: the comment on #1611 says fasta meets the same bytes-on-stdout gap as mandelbrot. Fasta's output is ASCII, and #1859 had just closed that gap anyway.
6. **Traps:**

Fact: Core | A Benchmarks Game Rust entry whose threads take turns at a spin lock (fasta's Rust entry 7) never finishes under callgrind; count it with `taskset -c 0`, which `num_cpus` reads as one CPU.
Fact: Core | `game.nika`'s table head prints a problem's whole output, so a problem with a long output needs the `shown` filter (an md5 sum).
Fact: syntax gaps | A top-level `const` does not parse and an item-level `immutable` is not built yet; bind a constant inside the function that reads it.
Fact: syntax gaps | There is no `b'c'` byte literal; write `'c' as u8`, and build `Bytes` with `Bytes(vec)`, never `Bytes::from` (that draws a false NK1117).
