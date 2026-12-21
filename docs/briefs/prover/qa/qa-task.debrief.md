1. The most time went to the two 10+ minute `lower-std`/build cycles. The first failed on a refusal that `nikaia check` takes 2m40 to show, and I bisected it with three of those checks. A third cycle was needed because `walk-version` only showed up in pre-push, after the first cycle.
2. I looked up several things the brief could have given me:
   - `scripts/warnings.nika` counts only the PATHs you name, so a bare run says "0 files, green". The failing files had to be read out of the input.
   - What fixes NK1111, NK1394 and NK1350.
   - The `walk-version` rule (raise `y` when a walk file changes) and that `bounds_proven.nika` holds `WALK_VERSION`.
   - Which `.nika` forms parse: `x[k]? ?? ""` does not.
3. Checks:
   - Useful: warnings with paths, `check` of `package_graph.nika`, the `lower-std` fixpoint, pre-push, and the one touched test.
   - Wasted: the bare `warnings.nika` run, and the full-package `check` used for bisecting, 2m40 each.
   - I never ran the first cycle's result through pre-push before the second cycle, which would have shown `walk-version` early.
4. One change: the QA brief should say "a change to a `bounds_*.nika` file also needs `WALK_VERSION` raised (y for a pure refactor). Run `pre-push -- --only walk-version,warnings` before the first lower-std cycle." That would have saved a whole cycle.
5. The input lacked three things:
   - The warnings list gave no hint that NK1394 or NK1350 fixes can trigger a keep-inference refusal. I put this under `rules-gap`.
   - `knowledge: Scripts | warnings.nika needs PATH args; with none it counts 0 files and prints green.`
   - `knowledge: Prover | Any edit to bounds_*.nika makes pre-push's walk-version red until WALK_VERSION's y (refactor) or x is raised in bounds_proven.nika.`
6. Traps:
   - Fact: Core | Making a param `keep` in package_graph.nika (`graph_place`'s `fixed`) made `nikaia check` refuse an unrelated `graph_last` with NK2302; bind the argument to a `let` instead.
   - Fact: Core | `x[k]? ?? ""` is a parse error; use `map.get(k) ?? ""`.
   - Fact: Scripts | NK1111 flags `{ ident }` in a plain string, so write `{ print $0 }` in awk text.
7. Fact: Ledger and bounds proofs | `nikaia check <package file>` of the compiler package takes about 2m40 (2026-12-21, b39643ba) and `lower-std` after a `bounds_*.nika` change takes 10+ minutes. Both times, `nikaia.proofs` changed after regeneration and was committed.
