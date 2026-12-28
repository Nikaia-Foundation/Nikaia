1. **Most turns:** the two new map test programs. My first drafts were refused: `.chars()` drew NK1353, and handing views to functions that keep them drew NK1102 and NK1131. Then one program holding both maps made both keyed, because trust is decided per program, so I split it in two. After that, one extra rebuild cycle: a nested `if` inside a test assert in `hash.nika` lowered to a clippy `collapsible_if` error in `lowered/hash.rs`.
2. **Looked up:**
   - how the tests inside `runtime/*.nika` are run (`nikaia test --std --filter hash`);
   - that `hash.nika` is indented with spaces;
   - that a program is trusted only when it reads no untrusted input, so a keyed-map test has to read its keys from a file;
   - what HEAD's 1brc figures actually were.
3. **Checks:** `nikaia test --std --filter hash`, the `tests/compiler` map filter under both settings, a callgrind baseline and after-measurement of `1brc.nika`, clippy, fmt, pre-push and the `lower-std` fixpoint. The first clippy run (before I fixed the test) was the only one wasted. Running the baseline first was necessary, because the issue's figures were stale.
4. **One change:** the brief should hand over the current `1brc.nika` figures (or require a baseline at HEAD) and the command that runs the runtime `.nika` tests.
5. **What the issue lacked:**
   - `wrong I5`: the "Done when" baseline of 199.9/202.8 is stale; HEAD ef9668e41 counts 189.8 optimized and 191.8 safe.
   - `knowledge: Core | runtime .nika tests run with nikaia test --std --filter NAME`.
   - `knowledge: Lowering | trust is per program, so a test of a keyed map must read its keys from a file`.
6. Traps the next builder will meet:
   - Fact: Lowering | An `if` nested in a `.nika` test assert lowers to nested Rust `if`s that clippy refuses as `collapsible_if` in the lowered file; write it as a loop or a single condition.
   - Fact: Core | A test program that reads any fs input makes every map in it keyed; trusted-map and keyed-map tests need separate programs.
7. For the 1BRC area:
   - Fact: 1BRC | Key files are `crates/nikaia-std/src/runtime/hash.nika` (`text_words`, `text_hash`, `same_text`, `same_long`) and `crates/nikaia-std/src/map.rs` (the `with_key!` macro).
   - Fact: 1BRC | 2026-12-06, commit 93b1e752, 1M rows under callgrind, 1brc.nika at 16 units: 185.1 optimized, 189.1 safe, 186.0 overflow checks off; at 1 unit: 173.2, 176.2, 173.2; mispredictions 1.12–1.13.
   - Fact: 1BRC | 2026-12-06, ef9668e41, same setup: 189.8, 191.8, 189.8 at 16 units and 179.9, 185.0, 182.0 at 1 unit, the same as footnote ⁶ of `benches/brc/README.md`.
