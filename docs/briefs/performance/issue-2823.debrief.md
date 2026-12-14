1. **Most cost:** setting up the measurement. `nikaia build` wants a project and has no release flag; the optimized profile comes from `[build.x86_64-linux] opt-level = 3` in `nikaia.toml`, found in `benches/game/game.nika`. The LRA test also reads `tests/smtlib/…` relative to the project, so its first run failed. Next came two build cycles: one for NK1131 (`let mut sum = self.digits` under `keep self` is a view), one for the lambda capture that Rust refused.
2. **Looked up:** how the tethers test runs `lower --tethers`; `CheckRepeats.what == "lambda"` together with `frame_of`; how a `keep` parameter is rebound with `let mut x = x`; how the benches set the build profile and runtime config.
3. **Checks:** both build cycles, the probe matrix, the 17 filtered tests, the LRA test, callgrind and memcheck before and after, fmt, clippy, pre-push, then the commit dry run and the commit. Wasted: one dev-profile build of the spigot.
4. **One change:** a builder-facts recipe for measuring a Nikaia program optimized: project layout, `[build]` table, runtime.toml, `valgrind --tool=memcheck` for allocation counts.
5. **What the issue lacked:**
   - The lambda capture case (a twin moving a captured name): `rules-gap`.
   - `knowledge: Lowering | under \`keep self\`, \`let mut d = self.digits\` is a view of the field (NK1131); hand the field straight to a free fn with a \`keep\` parameter, then \`let mut own = kept\` there.`
   - The issue does not say how to get allocation counts: `broke I5`. Its measure line named the figure, not the command.
6. Traps:
   - `Fact: Lowering | A consuming lowering of \`x = x.m(..)\` must skip names captured by a lambda (CheckRepeats "lambda" with frame > frame_of(name)), else rustc refuses a move out of an FnMut capture.`
   - `Fact: Core | \`nikaia build\` has no release flag: an optimized build needs \`[build.x86_64-linux] opt-level = 3\` in the project's nikaia.toml (as benches/game/game.nika writes it).`
7. Measuring:
   - `Fact: Measuring | perf_bigint_spigot, opt-level 3, io-method blocking: Ir 29,799,275 → 27,515,797, allocs (memcheck) 20,974 → 18,083 (2026-11-23, commit 234e6689).`
   - `Fact: Measuring | logic an_lra_pivot_past_i64_resumes_in_bigint, built as a project with tests/smtlib copied in: Ir 15,555,797 → 15,468,242, allocs 35,744 → 35,244 (2026-11-23, commit 234e6689).`
