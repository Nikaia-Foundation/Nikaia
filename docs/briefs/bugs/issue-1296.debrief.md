1. **Most cost:** getting the test program to compile, which took about 4 turns. `Map` is not a type: it has to be `collections::HashMap`. That needs `use std::collections`, and a `sed` put the `use` line inside the struct. A `$S` export also didn't carry over to the next shell call. The build cycle itself took one background wait.
2. **Looked up:** where NK1105's "You're assigning" message comes from (`check_core_stmt.nika`, not the `check_exprs` / `check_expect` the issue suspected), and how a map index is typed (`check_core_index_of` in `check_core_places.nika`). `scripts/where.nika` printed NK1308 warnings before its answer, so I fell back to grep.
3. **Checks:** the old-binary probe, the build cycle, the new test with `--bless`, 42 related `tests/compiler` programs, `cargo fmt`, pre-push and clippy. Clippy on generated lowered Rust was probably wasted, since its lints are allowed on the tools module. The second `lower-std` changed nothing, as expected.
4. **Brief change:** the issue's Cause should name the function and line where the type gets stripped (`check_core_stmt_assign`, the `check_core_stmt_an_index` branch). That would have saved the search.
5. **What the issue lacked:**
   - `wrong I7: the strip is in check_core_stmt.nika check_core_stmt_assign, not check_exprs/check_expect` (it was marked suspected, so this is a minor miss).
   - `knowledge: Core | in a test program a map is collections::HashMap[K, V] with use std::collections; bare Map is NK1135`.
6. **Traps:**
   - `Fact: Core | shell variables such as $S do not carry over between Bash calls; write the full scratchpad path in each command or source a script.`
   - `Fact: Core | target/fast/nikaia run scripts/where.nika prints NK1308 warnings about its own fs reads before its answer; read past them or use grep -n.`
