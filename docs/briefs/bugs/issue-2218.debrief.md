1. **What cost the most:** the two background waits, the build cycle and the integration-test run, about 10 minutes each. In turns it was the second defect: once the checker was fixed, rustc refused a struct holding a mapping (NK1343). Finding out why took about 5 turns: the emitter's `derives` always writes `Debug, Clone`, and the runtime `Mapped` had neither.
2. **What I looked up:**
   - The contract key versus signature spelling (`[type."fs::Mapped"]` against `-> Mapped`).
   - Where named types are compared (`named_fits` in `ty.nika`).
   - How a module-prefixed type is lowered to Rust (`fs::Root` comes out as `fs::Root`).
   - That `derives` in `emit_types.nika` adds `Debug, Clone` to every struct.

   A note in the issue that std contracts must name a module type with its module would have saved the first three.
3. **Checks run:**
   - The probe and the fails-before run on `$NIKAIA_OLD`.
   - The cycle (old `lower-std`, build, new `lower-std`), then a rebuild after the `fs.rs` change.
   - The program tests by filter, and the `it` modules mentioning mappings (178 passed).
   - fmt, clippy and pre-push.

   Wasted: the first filtered run with `fs_a_mapping`, which matched my new test again and repeated its output. The `nikaia-std --lib fs::` run was also wasted: it matched 0 tests.
4. **One change to builder.md:** a line saying that a type newly allowed as a struct field must have `Debug` and `Clone` in its runtime type, because every lowered struct derives both. That would have saved the second probe-and-search round.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | std.contracts must write a module type with its module in every signature (-> fs::Mapped), or the checker types the value under the bare name and refuses a written fs::X.`
   - `rules-gap: the issue's probe had no field-holding-and-run shape, so the rustc failure for a struct holding the type (missing Debug/Clone) showed only after the checker fix.`
   - It did hold a probe and a suspected cause, which was close to the real one.
6. **Traps the next builder will meet:**
   - `Fact: Lowering and lower-std | emit_types.nika derives always writes Debug, Clone on a struct, so a std runtime type that can be a field needs both impls or the program fails in rustc with NK1343.`
   - `Fact: Core | Bare module types still appear in std.contracts signatures (Connection 5, Listener 3, Writer 4, Fixed 4, counted 2026-11-22 at 44ef610d1), and each probably has the same NK1102/NK1103 refusal as fs::Mapped (#2218), so qualify them before writing such a type in a program.`
7. `Fact: none`
