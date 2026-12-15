1. **Most cost:** the cost measurement. My first figure was wrong because a project build links the working-tree std. After that came three tries to win back the +2.6 % seen in an unoptimized build; at opt-level 3 the cost is +0.22 %. Next was a Nikaia `TimedByteStream` that I dropped (its lowered throws sum hides `task::TimedOut` from `error::holds`); its `lower-std` took 9 minutes. Last was a missing comma in `emit_core_args`, found only by the test.
2. **Looked up:**
   - how a `(within)` entry is routed (`facts.within_calls`, `emit_catch_is_a_timed_read`);
   - how `net::ReadFailed` is opened in a catch;
   - where the arguments of a stream walk are written (`emit_core_args` options loop).
   The brief could have named all three.
3. **Checks run:**
   - one probe (`nikaia lower` of a walk);
   - two build cycles;
   - the new test in both settings, plus the `io_standard_input`, `a_within_form` and `--filter within` tests;
   - clippy, `cargo fmt`, the `io::` unit tests and pre-push.

   Wasted:
   - the `io::` unit test run (0 tests);
   - the release callgrind script;
   - the dev-profile measurements: only the opt-level 3 figure counts.
4. **One change:** a line in the brief such as "measure the program at `opt-level = 3`, against a HEAD sysroot via `NIKAIA_SYSROOT`". That would have saved about a quarter of the run.
5. **What the issue lacked:**
   - `knowledge: Lowering | a std walk written in Nikaia gets a __NikaiaThrows sum as its step error, which error::holds and a catch arm on task::TimedOut do not see through, so a timed walk's error must be the Rust net::ReadFailed.`
   - `rules-gap`: the issue did not say whether `within:` is an option on the plain entries or a `(within)` entry of its own. That choice decides D3. I chose separate entries and reported it as a Deviation.
6. **Traps for the next builder:**
   - `Fact: Core | A project build links the working-tree std, so a "before" figure needs NIKAIA_SYSROOT pointing at a crates/ copy taken from HEAD.`
   - `Fact: Core | nikaia fmt from target/fast re-indents if/else arms under a multi-line condition in compiler .nika files that pre-push's fmt accepts; reapply only your own hunks with git diff -w | git apply --ignore-whitespace.`
   - `Fact: Lowering | the opt-level in [build.<target>] of nikaia.toml takes an integer (3); the string "3" is refused.`
7. **For the next builder in this area:**
   - `Fact: Async and external waits | the (within) entries are in std.contracts after io::bytes, the walk code in crates/nikaia-std/src/io.rs (Lines/ByteLines<E: StepFails>, TimedBytes), the deadline argument in emit_core_args.nika (_within) and the loop catch in emit_stmt.nika near line 2990.`
   - `Fact: Async and external waits | measure: callgrind on a project summing io::lines() over seq 1 20000, io-method = "blocking", opt-level = 3: 3,933,261 Ir at d2fe068c4, 3,941,730 at a3ef9bcea (+0.22 %), 2026-12-14.`
