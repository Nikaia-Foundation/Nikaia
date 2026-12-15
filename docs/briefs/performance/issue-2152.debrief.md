1. **What cost the most:** the measurement. I ran the fresh-workshop check under callgrind four times. Each hung with about 2 s of CPU, and one waited 37 minutes, before I saw it was stuck. Plain runs without valgrind gave the sizes in under a minute each. Second came finding every place that needed a gate when built without the feature: rt/mod.rs, the `Interest` import, a test helper, tests/sockets.rs, and a clippy lint.
2. **What I looked up:** how `cr_bundle_manifest` receives the dependency text, and that project.rs already sets `default-features=false` for `reentrancy-check="no"`. Turning the feature off breaks that case unless project.rs also asks for `async-io`. The brief could have said both.
3. **Checks run:**
   - Useful: `cargo check` and clippy with and without the feature; the `rt::` and `error::` unit tests; the no-default `--lib` tests; `it reentrancy_switch::`; tests/compiler filtered to the new tests and `comptime`; pre-push twice; the net-under-`reentrancy-check="no"` probe.
   - Wasted: every callgrind run, and the polling waits on them.
4. **One change:** builder.md should say that a fresh-cache `nikaia check` cannot be measured under callgrind. Size the cache and count the rlibs without valgrind; take instructions only from a warm run.
5. **What the issue lacked:**
   - `broke I5`: it asked for the instruction count of a fresh workshop, but gave no command known to produce one.
   - `knowledge: Core | project.rs inserts default-features=false into a program's std dependency when reentrancy-check="no", so every new default-on std feature must also be named there.`
6. **Traps:**
   - `Fact: Core | Under valgrind, `nikaia check` on an empty NIKAIA_CACHE_DIR hangs with near-zero CPU and ignores SIGTERM, so measure cache size and rlib count without valgrind and kill a hung run with -9.`
   - `Fact: Lowering | The comptime bundle's dependency lines are TOML text like "nikaia-std" = { path = ... }, built by runtime_dependencies_for, and cr_bundle_manifest edits them as strings.`
