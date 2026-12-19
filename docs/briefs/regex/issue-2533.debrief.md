1. **Most cost:** the bootstrap. The new runtime `.nika` (`regex_known.nika`) and its Rust forwarder in `regex.rs` depend on each other. The first `lower-std` failed on `crate::runtime::compiled_known`, so I stubbed `regex.rs`, lowered, and restored it. After that came two extra `lower-std` rounds for Option slips: NK1125 `?.len()`/`?.clone()`, NK1205 `match` on `T?`, and NK2105 `??` moves its operand.
2. **Looked up:**
   - ADR-regex-v2 D3/D4, ADR-333 D3 and how #906 built it (same-file only, via `comptime_params`/value copies).
   - That ledger signatures had no `comptime` spelling.
   - The `fs::size` → `runtime::tree_size` forwarder precedent.
   - That nikaia-compiler links nikaia-std's regex engine.
   
   The brief could have named all of these.
3. **Checks run:**
   - The `regex_compile` and `regex` test filters (`--both-settings`), and the `comptime` filter.
   - The fails-before run on `$NIKAIA_OLD` (NK1171).
   - `cargo clippy`, `cargo test -p nikaia-compiler --lib` (0 tests), pre-push with `expectations`.
   
   **Wasted:** the `nikaia-std --lib regex` run (0 tests), and the first stderr bless, which `fmt` invalidated by shifting columns.
4. **One change:** builder.md should say "run `nikaia fmt` on new test `.nika` files *before* `--bless-stderr`", and say how to add a runtime `.nika` with a Rust forwarder: stub the forwarder, `lower-std`, restore.
5. **What the issue lacked:**
   - The issue did not say that library (ledger) signatures cannot carry `comptime`, nor that #906 covers same-file functions only: `rules-gap`.
   - It did not say where the regex engine is reachable from the checker: `knowledge: Lowering | nikaia-compiler depends on nikaia-std, so checker .nika can call std::regex::dynamic at build time (same engine as run time)`.
6. Traps:
   - `Fact: Lowering | A new crates/nikaia-std/src/runtime/*.nika called from a std .rs forwarder needs the forwarder stubbed for the first lower-std, since runtime/lowered/X.rs does not exist yet.`
   - `Fact: Core | nikaia fmt turns test indentation into tabs and shifts stderr columns, so fmt new tests before blessing .stderr.`
   - `Fact: Lowering | `match opt ?? fallback` moves `opt` (NK2105 on a later use), so write `match opt?.clone() ?? fallback`.`
7. `Fact: none` (no topic section named; no measurement made).
