1. **Most time:** counting sites over packages/ one file at a time. `check --bounds` re-proves the whole of packages/logic for each file, about 4 minutes each. Two background runs hit the 10-minute limit before I narrowed the count to the files that read outside data. The stale-binary build cost another 2 minutes.
2. **Looked up:** most of #1572 was already built, which only `git log --grep` showed; the brief could have said so. I also had to find that std has no `Request::query` (it is `http1::Head::query`), and that `tools/` had moved to `compiler/`.
3. **Checks:** useful were the build from HEAD, the two probes, blessing the new test, `lower-std --bounds` and pre-push. Wasted were the file-by-file `check --bounds` over all of packages/logic, and the poll loops waiting on it.
4. **Change that would save the most:** the brief should list which *To build* items earlier commits already finished, or the driver should fill that in from the `Part of #N` commits.
5. **What the issue lacked:**
   - `wrong I3`: it names `crates/nikaia-std/src/tools/bounds_walk.nika`, which has moved to `compiler/`.
   - `wrong I5`: it names an http `Request::query`, which std does not have; the real one is `http1::Head::query`.
   - `rules-gap`: no rule asks a long-running issue to keep a list of which items are done.
   - `knowledge: Prover | lower-std --bounds prints outside-data rows as "  outside LINE ..."; zero such rows means no NK1302 site in the toolchain.`
6. **Traps the next builder will meet:**
   - `Fact: Prover | check --bounds on one file of a large package (packages/logic) re-proves the whole package, about 4 minutes per file; count a package's sites only in the files that use std::io, fs, net, env or process.`
   - `Fact: Core | A merge into develop can bring prover_walk.nika changes newer than target/fast/nikaia; the since-the-binary git log lists only the merge commit, so read its diff --stat before trusting the binary.`
