1. **Most time:** building an "after" yaml binary against a patched winnow-grammar. The first try (a `NIKAIA_SYSROOT` copy with a path pin) failed with E0277. The second (a project `.cargo/config.toml` `[patch]`) was silently ignored. The third (a scratch `CARGO_HOME` with the `[patch]`) worked. That cost three build rounds.
2. **Looked up:** where the first-byte guard is decided: winnow-grammar's `first_bytes.rs` and `codegen/variants.rs`, not `emit_grammar.nika`. Also how the bench builds and runs its programs (`bench.nika`), and that the compiler bakes the engine's source in (`NIKAIA_RUNTIME_WINNOW_GRAMMAR`).
3. **Checks run:**
   - Useful: callgrind with call counts on the existing bench binary (showed item 1 already built); the model unit test, also run against the unfixed code; winnow-grammar's suite and clippy; the A/B on 4 inputs × 2 programs; the new test with both settings; pre-push.
   - Wasted: the first two A/B builds, and three `catch { error.… }` probe variants inside `println`.
4. **One change:** builder-facts should say how to build a program against a patched winnow-grammar (the scratch `CARGO_HOME` recipe). Every engine A/B needs it.
5. **What the issue lacked:**
   - `wrong I7`: the cause pointed at `emit_grammar.nika` and at a predicate arm turning the guard off for the whole choice. In fact winnow-grammar guards each arm itself; only `text(p)`, `bytes(p)` and `intern(p)` had no set.
   - `broke I9`: item 1 was already built (winnow-grammar `9d2782e`) when the issue went `ready`. Its figures (3,812 M) were from 2026-12-04 and stale.
   - `rules-gap`: no rule asks an issue whose cause may sit in an external crate (winnow-grammar) to say so, or to plan the PR, merge and pin bump.
6. **Traps for the next builder:**
   - Fact: Core | A program build takes winnow-grammar's source from the compiler binary (`NIKAIA_RUNTIME_WINNOW_GRAMMAR`) and reads no project `.cargo/config.toml`. To build against a patched engine, use a scratch `CARGO_HOME` whose `registry` and `git` link to `/root/.cargo/` and whose `config.toml` holds a `[patch."https://github.com/keywan-ghadami/winnow-grammar"]` path entry.
   - Fact: Core | A grammar's first-byte guard is decided in winnow-grammar (`winnow-grammar-model/src/first_bytes.rs`, used in `codegen/variants.rs`), not in `emit_grammar.nika`.
   - Fact: Probes | `println(f() catch { error.line })` is refused (NK: unknown type); a caught `ParseError` inside a call argument can only yield a literal.
7. **For the next builder in this area:**
   - Fact: Measuring | Rule call counts of a yaml bench binary: `valgrind --tool=callgrind BIN target/yaml-bench/inputs/large.yaml`, then `callgrind_annotate --tree=both --inclusive=yes --threshold=100` and the `<` lines' `(Nx)` above `* parse_RULE_inner`. Each run takes about 15 s.
   - Fact: Measuring | 2026-12-12, b9026e3 → b9026e3 + branch `claude/first-bytes-captures` (2131c53), checks off: `events` large 2,314.3 → 2,245.1 M, `load` large 3,874.0 → 3,755.1 M; `Props` calls 551,589 → 733.
