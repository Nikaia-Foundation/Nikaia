1. **Most cost:** getting a repeatable measurement. The same binary gave 1.84 G, then 0.98 G Ir on a second `check` (file cache hit); an empty `NIKAIA_CACHE_DIR` gave 35 G; `NIKAIA_LOWER_CACHE_SALT` changed nothing. After that, the run-`iter` defect (two cycles plus a debug build) and the 10-minute re-proving cycle after the prover change.
2. **Looked up:** callgrind call counts per caller (wrote awk/perl around `--tree=caller`); that `packages/logic` lowers into `nikaia_compiler::logic`; that `Text` is a `Vec` by ADR-text-representation-v2; that text is cut only through `.bytes[a..<b]`.
3. **Checks run:** callgrind runs, three cycles, filters (bounds, prove, proof, element, slice), `packages/logic` test, pre-push. **Wasted:** three measurements against warm or empty caches, the `--skip` run (flag does not exist), the first cycle with the wrong fix.
4. **Change to builder.md:** in *Measuring*, give the repeatable compile measurement (a fresh copy of the file with a unique comment, warm std cache) and a ready caller-count script.
5. **What the issue lacked:**
   - `wrong I5`: its figures predate #3298 and name no command.
   - `broke I4`: *Done when* (half the calls) cannot be reached by the *To build* items without a design decision (interned names or inline short text).
   - `knowledge: Measuring | nikaia check F caches F's results by content, so an A/B needs a fresh copy of F with a unique comment.`
6. **Traps for the next builder:**
   - `Fact: Measuring | A second nikaia check of an unchanged file reuses its cached results (1.84 G to 0.98 G Ir), NIKAIA_LOWER_CACHE_SALT does not prevent it, and an empty NIKAIA_CACHE_DIR re-derives std (35 G Ir); append a unique comment to a fresh copy instead.`
   - `Fact: Measuring | Each compile runs orchestrator::cache::prune over the whole shared cache, about 240k allocator calls that grow with the cache, which skews A/B runs made at different times.`
   - `Fact: Core | nikaia test has no --skip; run a known develop-red test on $NIKAIA_OLD instead.`
7. **Figures for the next builder:**
   - `Fact: Measuring | Allocator calls are the summed "(Nx)" callers of __rust_alloc/__rust_dealloc/__rust_realloc in callgrind_annotate --tree=caller --inclusive=yes --threshold=100.`
   - `Fact: Measuring | check of byteset_every_search_is_the_byte_by_byte_one.nika: 1,896,974,695 Ir and 5,189,298 allocator calls at a6e9e6cc6; 1,864,825,261 Ir and 4,677,552 at 82f82ab20 (2026-12-20).`
   - `Fact: Measuring | check of scripts/gate.nika: 1,057,942,577 Ir and 3,356,740 calls at a6e9e6cc6; 1,041,774,425 Ir and 3,180,461 at 82f82ab20 (2026-12-20).`
   - `Fact: Measuring | The remaining allocations are mostly Text name copies in the prover's BTreeMap/BTreeSet<Text> (to_string 165k, clone_subtree 215k, insert_entry 168k at a6e9e6cc6).`
