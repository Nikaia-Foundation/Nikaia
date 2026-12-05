# Draft of #3254 item 4 (one body), not committed

`issue-3254.item4-draft.diff` (against develop of 2026-12-05, before the
item 1-3 commits) builds and lower-stds to a fixpoint: no `__unchecked` in std,
the prover's `CallReach::Through(names, checks)` carries every precondition over
the callee's parameters, the emitter binds a Through call's arguments
(`hoisted_args`) and checks them over the parameter names (`self` replaced by
the receiver), method calls read their reach by
`(method_callees[on_node], written(receiver, args))`, `result@N` goals become
Through (fixes the warn-mode NK1343). Probe matrix m1-m6 ran right at warn.

Why it is not committed: a call to a function of the package's *other file*
does not know the callee's precondition (the file's `own` ledger has no
`requires` until the package's published contracts are merged at the end of
lowering, `project_lower_published`), so it was neither proved nor refused and
reached the checked entry. With one body it runs unchecked:

    src/lib_part.nika: pub fn need(n: i64) -> i64 { assert(n >= 1); return n }
    src/main.nika:     fn main() throws { println(need(0)) }
    nikaia run   # develop: stops, `precondition of need: n >= 1`; draft: prints 0

The draft's prover change (foreign call = claim of the program) only bites
across packages. `issue-3254.cross-file-test.nika` is the test for when the
package's files see each other's preconditions.
