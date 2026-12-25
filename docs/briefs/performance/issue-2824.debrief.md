1. **Most cost:** getting the new test to build. It took three tries: NK1111 on a last-use `.clone()`, NK2105 because `compare` keeps its argument, then NK1343 because `compare` is private. Setting up the measurement went quickly, since #2823's debrief already gave the method.
2. **Looked up:** how #2823 measured, in its debrief: an opt-level 3 project with `[build.x86_64-linux]`, `runtime.toml`, memcheck for allocation counts, and `tests/smtlib` copied in. Also that `lower-std` re-lowers a std `.nika` in under a second, and that programs build against the source tree's `bigint.rs`. That last point meant the before/after comparison needed no compiler build.
3. **Checks run:** the BigInt filter in tests/compiler (9 programs), the whole logic package (3 min), measure before/after, the compiler build plus the lower-std fixpoint, pre-push, and the dry runs. None were wasted. The compiler build changed no behaviour, but the rules require it.
4. **One change:** a committed measuring script for programs, e.g. `scripts/measure_program.nika FILE [--dep PKG] [--data DIR]`, which builds at opt-level 3, prints Ir and allocations and checks the output is unchanged. Two builders have now written the same shell script by hand.
5. **Issue:**
   - `broke I5`: item 4 says "per docs/measuring.md", but that file has no recipe for allocation counts or for a package test that reads data files.
   - `knowledge: Measuring | a std .nika change shows up in a program built against the source tree right after lower-std, without a compiler rebuild, so the before/after figures need only one tree`.
6. Traps for the next builder:
   - `Fact: Core | calling an Ord/Eq trait method directly on a std type (`a.compare(b)`) passes the checker but fails NK1343 "method is private": the generated inherent method has no `pub`.`
   - `Fact: Tests and the gate | `Ord::compare` keeps its argument (NK2105 on a later read), so a test writes `x.compare(x.clone())`.`
7. For the next builder in the measuring area:
   - `Fact: Measuring | recipe: a scratch project with `[build.x86_64-linux] opt-level = 3, codegen-units = 1, incremental = false`, plus `[dependencies] logic = { path = ... }` for the LRA test and `tests/smtlib/lra_pivot_past_i64.smt2` copied in; run with `NIKAIA_RUNTIME_CONFIG` set to a file holding `io-method = "blocking"`, under callgrind and then `valgrind --tool=memcheck` (the "total heap usage" line).`
   - `Fact: Measuring | perf_bigint_spigot: Ir 27,515,737 → 21,018,870, allocs 18,083 → 12,740 (2026-11-23, commit 5686dd29).`
   - `Fact: Measuring | logic an_lra_pivot_past_i64_resumes_in_bigint: Ir 15,477,701 → 13,246,805, allocs 35,244 → 25,934; gcd 24.4 % inclusive, malloc+free still about 35 % of Ir (2026-11-23, commit 5686dd29).`
   - `Fact: Measuring | key file crates/nikaia-std/src/bigint.nika: a one-digit magnitude sits in `low` with `digits` empty, a longer one is all in `digits` with `low` 0 (2026-11-23, commit 5686dd29).`
