Result: done
Tests: `a_build_time_cycle_across_directories` and `two_directories_use_each_other` pass at both settings, and the first fails on the old compiler; on the final build the filters `build_time` 17, `comptime` 72, `two_directories` 3 and `director` 13 passed, 0 failed; one build earlier (only a needless `.clone()` removed since) `dependency` 43, `default` 42, `package` 87, `grammar` 215, `constant` 12, `ring_` 61 and 163 Rust tests on build-time code passed, 0 failed; the full suite was not run
Gate: green
Deviation: the directories of a cycle are not inferred in one joint inference but each from what it declares, then again against the others until nothing changes; every probe gave the expected answers. Glue in Rust was changed (`modules.rs`, `sysroot.rs`, `comptime_run.rs`, `grammar_run.rs`, one field in the test `dependency_ledger.rs`), to be listed for #557 / #125; the build-time commit leaves 28 lines of Rust fewer
Found: a trait method cannot hand out a struct that holds a view of `self`: `trait Names { fn held(ref self, at: i64) -> Held from self sync }` with `return Held { name: self.names[at], n: at }` in the impl is `NK1104`, and without `from self` it is `NK2302`
Found: a lambda that returns a value holding views of its captures passes the checker and fails in rustc with "lifetime may not live long enough": parameter `declared: fn(i64) -> Vec[ParsedView]`, argument `fn(at) { [views[at].clone()] }`
Found: read from the code (`comptime_worked_out_ahead`), not run: a constant without a written type whose value runs code is not worked out ahead for a reader above it or in another package: `pub comptime NEXT: i64 = C + 1` above `pub comptime C = add(1, 2)`
Needs: none
Changelog: Two directories of a project may use one another, in their functions, types and build-time values, and only a cycle of the build-time values themselves is refused, with `NK1168`.
Issue: complete
Owner: none
Comment: none
Friction: a symbol of another file was looked up in the current file's word table, so an alias `m` was read as the enum `Mode` and the wrong `NK1127` followed; finding it took about a dozen fixture variants, and a last `.clone()` that only pre-push reported cost one more full build
Pushed: local 227afe8b2069ed7ccb323d301bfbb0b8340800f0
Commit: Build-time values of directories that use one another (Fixes #6136)
Files: crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/views.rs tests/compiler/tests/a_tuple_a_walk_finds_is_lent.nika tests/compiler/tests/a_tuple_a_walk_finds_is_lent.stdout crates/nikaia-compiler/src/emit_contracts.nika crates/nikaia-compiler/src/emit_reach.nika crates/nikaia-compiler/src/emit_tables.nika crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/ledger_ops.nika crates/nikaia-compiler/src/lowered/emit_contracts.rs crates/nikaia-compiler/src/lowered/emit_reach.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/lowered/ledger_ops.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/project_members.nika crates/nikaia-compiler/src/ty.nika crates/nikaia/src/modules.rs crates/nikaia/src/sysroot.rs crates/nikaia/tests/it/dependency_ledger.rs tests/compiler/directory_packages/cycle/nikaia.toml tests/compiler/directory_packages/cycle/src/http/http.nika tests/compiler/directory_packages/cycle/src/main.nika tests/compiler/directory_packages/cycle/src/model/model.nika tests/compiler/tests/two_directories_use_each_other.nika tests/compiler/tests/two_directories_use_each_other.stdout crates/nikaia-compiler/src/build_eval.nika crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/check_host.nika crates/nikaia-compiler/src/comptime_tree.nika crates/nikaia-compiler/src/lowered/build_eval.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/check_host.rs crates/nikaia-compiler/src/lowered/comptime_tree.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/grammar_run.rs tests/compiler/directory_packages/ring/nikaia.toml tests/compiler/directory_packages/ring/src/http/http.nika tests/compiler/directory_packages/ring/src/main.nika tests/compiler/directory_packages/ring/src/model/model.nika tests/compiler/directory_packages/values/nikaia.toml tests/compiler/directory_packages/values/src/http/http.nika tests/compiler/directory_packages/values/src/main.nika tests/compiler/directory_packages/values/src/model/model.nika tests/compiler/tests/a_build_time_cycle_across_directories.nika tests/compiler/tests/a_build_time_cycle_across_directories.stdout

> "Two directories of a project may use one another in a cycle" (#6136) is finished. Both items are built, both tests pass, and there are three local commits, not pushed.
> 
> **What works now**
> - **Inference (`697e50b164`):** directories under `src/` that use one another build and run. Effects, views and parameter modes that cross the cycle come out as they would in one package. A cycle between `[dependencies]` packages is still refused.
> - **Build-time values (`227afe8b20`, `Fixes #6136`):**
>   - A cycle of `comptime` values across two directories is `NK1168`, with the chain named.
>   - A value that reads the other directory without a cycle builds, even when a function calls back and forth or the constant it reads runs code.
> - **A defect fixed on the way (`00b44b6125`):** a tuple that `find`, `next` or `last` hands out of a list was treated as owned, so reading it was refused as a move. It has its own test.
> 
> **Also fixed by this**
> - Within one package, a constant that reads a later one, or one in another file, whose value runs code was `NK1127`. It now works.
> - A function of a directory or dependency that reads a constant of its own package was `NK1152` at build time. It now works.
> 
> **How I checked it**
> - The build-time test fails on the old compiler: `NK1152` and `NK1127` in the fixture that should build, and `NK1127` instead of `NK1168` for the cycle.
> - On the final build, the filters `build_time`, `comptime`, `two_directories` and `director` pass at both settings.
> - `dependency`, `default`, `package`, `grammar`, `constant` and 163 Rust tests on build-time code passed one build earlier. The only change since then removes a needless `.clone()`.
> - Clippy, formatting and pre-push are green. I did not run the full suite.
> 
> **Built differently from the issue**
> - The issue asks for the cycle to be inferred together. I start each directory from what it declares and infer them again against each other until nothing changes, instead of one joint inference. All my probes gave the expected answers.
> 
> **Rust, for #557 / #125**
> - The build-time commit changes only glue in `comptime_run.rs` and `grammar_run.rs`, with 28 lines fewer in total; `with_the_traits_of` is gone.
> - The inference commit adds glue in `modules.rs` and `sysroot.rs`, and one field in a Rust test.
> 
> **What else I saw broken or limited**
> 
> Found: a trait method cannot hand out a struct that holds a view of `self`. The `impl` is `NK2302` without `from self` and `NK1104` with it:
> ```
> struct Held { name: String, n: i64 }
> trait Names { fn held(ref self, at: i64) -> Held from self sync }
> // in the impl:
> return Held { name: self.names[at], n: at }
> ```
> 
> Found: a lambda that returns a value holding views of what it captures passes the checker, then fails in `rustc` with "lifetime may not live long enough":
> ```
> declared: fn(i64) -> Vec[ParsedView]   // the parameter
> fn(at) { [views[at].clone()] }         // the argument
> ```
> 
> Found: a constant with no written type whose value runs code is still not worked out ahead for a constant above it or in another package. I read this from the code and did not run it. The workaround for users is to write the type:
> ```
> pub comptime NEXT: i64 = C + 1
> pub comptime C = add(1, 2)     // works as `C: i64`
> ```
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
