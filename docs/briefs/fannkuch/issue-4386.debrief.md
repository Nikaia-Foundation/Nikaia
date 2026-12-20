1. **Most time:** building the first form the decision named (keep the read's check, as #4355 does). It took a re-proving `lower-std` cycle, about 20 minutes, before the count showed that LLVM removes the kept check itself and still calls `memmove`. A source-level twin of the loop would have shown the same in one minute.
2. **Looked up:** the hand-count recipe at x86-64 (it was in the #4303 debrief, not in the issue), how a `tests/compiler` test reads lowered Rust (`nikaia lower` on a scratch package), `facts.array_lengths` as the emitter's source for `N`, and where a plain range `for` is written (`emit_stmt_for`).
3. **Checks run:**
   - Hand counts under callgrind: eq/ge before, after the kept check, three source twins (gc, gs, eqx), and after the fix.
   - `objdump` for the `memmove` call site, a plain-Rust model of `fannkuch_bytes`, the new tests, filtered `tests/compiler` runs, clippy, pre-push.
   - Wasted: the plain-Rust model (it did not reproduce the Nikaia build), and the whole bounds rule cycle including its `.bounds` test.
4. **One change:** builder.md should say that a cost fix is first measured as a hand-written twin at the source level, or in the generated Rust, before the compiler is changed.
5. **What the issue lacked:**
   - `knowledge: Measuring | an x86-64 count of a game benchmark is a hand build: copy target/game-bench/<name>/{nikaia.toml,runtime.toml}, RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64, then callgrind with NIKAIA_RUNTIME_CONFIG=runtime.toml`.
   - `wrong I7`: the comment's first suggested form (keep the check, as #4355) cannot work here; LLVM proves `r < 15` itself in the `>=` form.
6. Traps:
   - `Fact: Lowering and lower-std | LLVM drops a kept index check it can prove itself, so keeping a check does not stop it turning a short proven copy loop into memmove; a conditional store over the constant width does.`
   - `Fact: Core | nikaia fmt writes a trailing comma in a struct pattern broken over lines, which the parser refused until bb6a0161.`
7. Next builder in this area:
   - `Fact: Benchmarks Game | fannkuch_bytes at x86-64, n 10, 2026-12-20, 3389d2d0: with the r >= n - 1 exit, 623,930,975 Ir (171.9 a permutation) with no memmove; the old r == n - 1 form 625,537,333 (172.4).`
   - `Fact: Benchmarks Game | the short copy loop lowering is emit_stmt_short_copy_width in emit_stmt.nika, ADR-prover-checks-v2 D11, test a_short_copy_loop_runs_over_the_whole_width.`
