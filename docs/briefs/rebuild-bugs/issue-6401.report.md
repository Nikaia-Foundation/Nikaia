Result: done
Tests: `a_small_pub_fn_of_a_dependency_is_written_inline` showed no automatic hint on the old compiler and passes now; 9 touched `tests/compiler` programs pass with `--both-settings`; `it` filters `map_seeds:: specification:: inline` 48 passed; `perfgate --digests` green; the probe counts 36,235,661 instructions on the final compiler (53,235,845 on the old one)
Gate: green
Deviation: build times were taken with `std` already built, so they cover only the program and its packages, and on a build with a temporary limit switch (0 against 32), not on the final binary; its instructions and sizes were recounted. The regenerated lowered json package, behind `packages/json` at HEAD, went into the compiler commit because `lower-std` rewrote it
Found: a copy of `examples/fortunes` outside the repository, with the path to `packages/http` made absolute, does not build; whether the original does is unchecked: "`root` is a parameter of the `pub` function `this function`: a caller the compiler cannot see chooses the value, so nothing here says what it holds." and "2 type errors"
Needs: none
Changelog: Small `pub fn`s and methods of a dependency are now inlined into the calling program without a written `@inline`, so hiding a field behind them no longer slows a tight loop.
Issue: complete
Owner: none
Comment: #6395, a small `pub fn` of a dependency is now written `#[inline]` by the compiler, so its figures for a private field behind a package's functions need a recount (#6401's probe: 53.2 M to 36.2 M instructions)
Friction: the first limit sweep showed no hints at any limit, because the lowering cache did not know the temporary environment switch; it had to be repeated with `--no-cache`
Pushed: local e926559903ee4a2cba587cd915ea630383d936f2
Commit: ADR-370 D2: the small `pub fn` of a dependency is the fourth case (Fixes #6401)
Files: crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_walk.rs crates/nikaia-compiler/src/lowered/json/lowered.rs crates/nikaia-compiler/src/lowered/json/lowered/main.rs tests/compiler/tests/a_small_pub_fn_of_a_dependency_is_written_inline.nika tests/compiler/tests/a_small_pub_fn_of_a_dependency_is_written_inline.stdout docs/specification/10-nikaia-light.md docs/specification/adr/adr-370.md
Fixes: #6401

> Issue #6401 is finished: a small `pub fn` of a dependency now gets `#[inline]` from the compiler. Your probe, with no `@inline` written, drops from 53.2 M to 36.2 M instructions, the same as in a single package (the target was 39.3 M). It is in two local commits, `7727a1ea` (compiler and test) and `e9265599` (ADR-370 and Part I 5.6, `Fixes #6401`); nothing is pushed.
> 
> **The rule:** the body holds at most 32 expressions, doesn't pause, and has no loop, no `f"…"` and no `dsl` block. A written `@inline…` or `@cold` wins. The program's own package gets no such hint.
> 
> **The remaining three instructions per row:** they came from the constructor `Rows()`, which stayed a call and kept the list in memory. The same rule marks it, so nothing else was needed.
> 
> **What the hint costs** (rustc 1.101.0; same compiler with the hint off and on; median of 15 builds, 3 for the last two):
> 
> | program | instructions | binary size (bytes) | build time (wall) |
> | --- | --- | --- | --- |
> | probe | 53,236,510 → 36,236,326 | 2,174,864 → 2,174,368 | -2.4 % |
> | `benches/template.nika` | 3,754,796 → 3,708,796 | 2,668,344 → 2,668,184 | +0.2 % |
> | `benches/json/tree` | 271,466,215 → 271,466,215 | 2,696,200 → 2,696,168 | -0.1 % |
> | `examples/hello-http` | not counted | -0.13 % | -2.2 % |
> | `tools/registry` | not counted | -0.01 % | +1.4 % |
> 
> - **Build times:** `std` was already built, so they cover only the program and its packages.
> - **Noise:** CPU time stayed below +2 % except for one figure: the fastest json build took 4.5 % more, while its median rose 0.35 %. I read that as noise.
> - **Why 32:** at 8 to 24 the template program runs 0.4 % more instructions than without the hint, and at 48 the json program runs 0.15 % more.
> - **std's small functions:** five of them, moved into a package, went from 61.2 M to 22.2 M.
> 
> **Checks:** the new test showed no hints on the old compiler and passes now. The touched tests pass under both settings, and clippy, pre-push (1,617 expectation tests) and `perfgate --digests` are green.
> 
> **Found:**
> - The lowered json package in the compiler was behind `packages/json` at HEAD (#6155). `lower-std` regenerated it, so those changes are in the first commit too.
> - Methods of a trait `impl` in a dependency, such as html's `render_into`, get no hint, because the issue covers only `pub` ones. I didn't measure them.
> - `std`'s own lowered files get no automatic hint either; they keep their hand-written `@inline`.
> - A copy of `examples/fortunes` outside the repository was refused with two raw-sink errors from `http`. I didn't check whether the original builds.
> 
> The new ADR-370 section falls under the four-eyes principle, so a second person should review it before it goes further.
