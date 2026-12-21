1. **Most cost:** telling a stale ledger apart from a real slowdown. `check --bounds packages/logic` timed at 1.7x, and I tried env-gated lowered builds, gdb samples and splitting the ledger by entry kind before the empty-ledger run settled it (about 15 turns, roughly 30 minutes). The second cost was undoing the whole-file `nikaia fmt` rewrite of six `packages/logic` files: zero-context patches put hunks in the wrong place, which took about 8 turns.
2. **Looked up:** how elements are named and dropped in `bounds_walk.nika` (`element_name`, `bounding_element_hit`, `bounding_forget_aliases`), how `Quot` reaches the solver and the checker (`lg_indexed`, `sv_cnf`), and that every `ref BoundsWalk` question goes through `bounding_known`. A pointer to "Quot is the model for a fresh-name node" would have saved several reads.
3. **Checks:** the cycle twice plus a final one, the three tests both settings, a per-test `check --bounds` diff old/new over all 247 `.bounds` (cheap and decisive), the `packages/logic` tests, callgrind on gate and game, native digests, clippy and pre-push. Wasted: four gated rebuilds and the gdb sampling, all spent chasing the ledger effect.
4. **Change to save the most:** a builder.md or facts line: "Time `check --bounds` of a package with a ledger only with each binary's own refreshed ledger, or both with empty ledgers."
5. **What the issue lacked:**
   - `broke I5`: the probe does not compile (`xs: mut Vec` is a reserved-word error, a second leading `assert` on `xs[j]` is NK1300, and there is no `main`).
   - `rules-gap`: item 6 names "the slowest tool file" without naming it or its measure command.
   - `knowledge: Prover | SolverTerm::Quot is the template for a fresh-name node: lg_linear names it, and lg_indexed and sv_cnf add its definition, so the solver and the checker agree.`
6. **Traps for the next builder:**
   - Fact: Prover | Timing `check --bounds` of `packages/logic` against HEAD's `nikaia.proofs` reads 1.7x slower after a walk change: its `unknown` entries start invariant searches whose new questions miss the ledger, so time it with each binary's own refreshed ledger or with both ledgers empty.
   - Fact: Core | `nikaia fmt` rewrites `packages/logic/src/*.nika` whole (4-space files), so leave those files unformatted.
   - Fact: Prover | `bounding_push(walk, facts, walk.arena.equal(..))` passes the checker but rustc refuses it with E0502; bind the call to a `let` first (the #1445 family).
   - Fact: Core | pre-push's `derived` check needs `cd packages/P && nikaia build` after any edit to a package's source, and the ledgers it writes go into the commit.
7. **For the next builder in this area:**
   - Fact: Prover | Key files: `packages/logic/src/logic_lia.nika` (`lg_definitions`, `lg_congruence`) and `bounds_walk.nika` (`bounding_read`, `bounding_element_link`, `bounding_linked`, `bounding_forget_written`).
   - Fact: Prover | `check --bounds packages/logic/src/sv_elim.nika`, empty ledger, 2026-12-06: 29.4 s at e0bdace1a, 28.5 s at acc390b6; checked sites 1062 → 1059.
   - Fact: Measuring | Callgrind, fast profile, `check --bounds`, 2026-12-06: `gate.nika` 857,261,722 → 859,357,378, `game.nika` 736,591,157 → 737,937,532 (e0bdace1a → acc390b6).
