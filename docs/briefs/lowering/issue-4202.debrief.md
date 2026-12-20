1. **Most time:** measuring. The first two before/after rounds were void: the old binary hit the build-time value cache. A comment does not change the value key, which is built from the printed sources. On top of that came three gdb sampling runs at 1 s intervals that showed almost nothing.
2. **Looked up:** whether `extern` declarations are package entries (`ledger_items.nika:676`). Also how the value cache is keyed and where it lives: `NIKAIA_CACHE_DIR`/`XDG_CACHE_HOME`, `comptime-value/`. And that `NIKAIA_LOWER_TIMES` prints per-file `check` lines. The brief could have named all three.
3. **Checks:** the 37 comptime test programs plus the new one, the `lower-std` fixpoint, clippy and `pre-push` all paid off. Wasted: the comment-forced measurement (2 rounds) and the three gdb sampling runs. The first `cargo build` came before I noticed the fmt reflow; clippy then compiled the re-lowered file, but I did not rebuild the binary.
4. **Brief change:** a *Measure* line in the issue giving the exact command, including how to force a value miss (append an unreached `fn` to the copy's `emit_sums.nika`).
5. **What the issue lacked:**
   - `wrong I5`: the 20.834 s figure did not reproduce. I measured 15.6–15.8 s with every value missing the cache and 4.2 s with hits.
   - `broke I5`: the measuring setup does not say how to make the values miss the cache. Without that, the "before" figure is a cache hit.
   - `rules-gap`: the issue said only `use` lines carry no name. `extern` blocks and a `fn` with no name also carry none, and those keep their file in the run.
   - `knowledge: Measuring | comptime value cache key` — the key holds the printed sources, so comments do not invalidate it.
6. **Traps for the next builder:**
   - Fact: Measuring | A `comptime` value miss is forced by a code change (an unreached `fn`), never a comment, because `value_key` reads the printed sources and drops comments.
   - Fact: Measuring | gdb `thread apply all bt 40` misses `comptime_computed`, which sits deeper than 40 frames; use a full `bt`, and even 1 s samples barely catch it.
7. **For the next builder in this area:**
   - Fact: Measuring | `NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=<fresh> nikaia lower-std --sysroot COPY/crates` prints a `check  FILE  Ns` line per file; grep `check  emit_sums`.
   - Fact: Measuring | `check emit_sums.nika` with its values missing the cache (2026-12-19, HEAD 0ff8403fe copy): 15.6/15.8 s on the old binary, 6.1/6.9 s after 0601051e; 4.2–4.4 s on a cache hit. The next slowest file is `bounds_walk.nika` at 3.3–4.4 s.
   - Fact: Measuring | `files` wall clock of a cold `lower-std` (2026-12-19): 44–45 s before 0601051e and 41.5–45 s after, so `emit_sums.nika` no longer sets that phase's length.
