1. **Most cost:** tracing below the function level. Rust's core lines don't show in `callgrind_annotate` until rust-src is installed and the `/rustc/<hash>` paths in the profile are rewritten. My first per-instruction parser also had an awk bug (mawk has no `strtonum`, then a missing brace). Waiting on the seven-workload measurement took the most wall time.
2. **Looked up:** the previous runs' measurement script and the 1BRC input, which existed only in `/tmp/claude/issue-3754-tune`. The switch was on the local branch `wip/3754-map-on-table`, not just in the issue comment. I also had to find out that `NIKAIA_SYSROOT` takes the `crates/` directory of a `git archive` copy, and that `@inline(never)` is the spelling (spec 5.6).
3. **Checks run:** callgrind of naive before and after, with line tables and then per instruction; `nm`/`addr2line` on the `bcmp` call site; the hint variant; all seven workloads; `--bounds` and `--asserts` of `table.nika`; the `lower-std` cycle; `pre-push`. Wasted: the build step in the cycle, since only std changed and no compiler source did.
4. **One change:** keep `benches/map/measure.nika`, a before/after sysroot from HEAD plus the patch, as a repository script. Every run of #3754 rebuilt that setup by hand.
5. **What the issue lacked:**
   - `rules-gap`: the measurement setup for the switch (script, input path, how the sysroots are laid out) was not in the issue or the repository.
   - `wrong I7`: the State put the cause around the map's lookup code. It was the growth path inlined into the caller's loop.
   - `knowledge: Measuring | callgrind_annotate shows Rust core's lines only after rust-src is installed and /rustc/<hash> in the profile is rewritten to the rust-src path.`
6. Traps:
   - `Fact: Measuring | naive's per-row memcmp in the switched build was CharSearcher::next_match under str::lines(): it shows when the loop around a map entry grows too large, so check with addr2line -i on the bcmp call site.`
   - `Fact: Lowering | a Nikaia fn without @inline may still be inlined whole by LLVM; a cold path such as growth needs @inline(never), as hashbrown's #[cold] #[inline(never)].`
7. Map table:
   - `Fact: Map table | 2026-12-15, 224cfaf1 against hashbrown at e5b23d634c: knuc +0.5 %, churn +3.2 %, std_map brc +5.4 %, 1brc +3.9 %, naive +6.5 % (394.07 M against 370.13 M Ir), k-nucleotide +0.5 %, binary-trees 0.`
   - `Fact: Map table | naive's remaining +23.9 M has the same branch count as hashbrown's build (88.57 M): the loop keeps values on the stack, and and_modify works the bucket address out from its index again; next try a find that returns the bucket pointer.`
