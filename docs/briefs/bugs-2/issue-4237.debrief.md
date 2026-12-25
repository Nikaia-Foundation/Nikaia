1. **Most time:** four `lower-std` and build cycles. One was wasted on `walks[index] ?? -1` (NK1211), and one on guessing that a slice receiver is `Ty::Pointed` when `std.contracts` spells it `Array[T, ?]`.
2. **Looked up:** how open numbers travel through a walk: `open_walks`, `open_walk_result` and `open_lambda_value` in `check_numbers4.nika`, `lambda_parameter` in `check_notes.nika`, the `let` in `check_core_stmt.nika`, `tuple_let` in `check_binds.nika`.
3. **Checks:** a matrix of about 45 probes on the old and new binaries, 13 test filters, fixpoint, clippy, fmt, pre-push. Wasted: the first matrix rerun (no new binary had been built), `cargo test -p nikaia-compiler --lib` (0 tests), and a second clippy run because I had cut the first one's output with `head`.
4. **One change:** the cycle command in `builder.md` should stop when the first `lower-std` refuses a file; it goes on to build and lower again for nothing (3m41s here).
5. **Issue:**
   - `complete` on the probe, the expected output and the suspected cause, which was right.
   - `knowledge: Lowering and lower-std | The facts of a walk of open numbers are keyed by the node of the call that makes it, so a reader handed a name goes through walk_node (check_numbers4.nika).`
6. **Traps:**
   - Fact: Core | `xs[i] ?? d` on a `Vec` is NK1211, since the index always has a value; write `xs.get(i) ?? d`.
   - Fact: Lowering and lower-std | `check_core_block` pops the block's names before it returns, so a fact about a lambda's last value is recorded inside it, as `open_tails` is.
   - Fact: Lowering and lower-std | The `Array` methods in `std.contracts` take `ref Array[T, ?]`, a `Ty::Named` with two arguments, so a match on `args.len() == 1` misses them.
   - Fact: Probes | `scripts/probe.nika -- --file` refuses a path outside the working directory; run a scratchpad probe with `target/fast/nikaia run FILE`.
7. **Next builder, open numbers:**
   - Fact: Open numbers | Key files are `check_numbers4.nika` (walks, lambda values), `check_numbers3.nika` (the type is decided and `facts.summed` written) and `check_flow.nika` (the maps).
   - Fact: Open numbers | Touched tests are `nikaia test --filter` with `open_number`, `sum`, `walk`, `window` and `lambda`: 20, 56, 107, 4 and 110 passed (2026-12-24, d7338684).
   - Fact: Open numbers | Still NK1343 on 2026-12-24 (d7338684): a `sum` after `map(fn(x) { 1 })`, a `sum` over a list of literal tuples, and `let p = [4, 5].iter()`.
