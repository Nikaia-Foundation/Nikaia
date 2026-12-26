1. **Most cost:** the name collision. I added a field `shape` to `BoundsWalk`, which already had one. `check` accepted the second declaration, so a whole `lower-std` cycle was spent before the struct literal drew NK1172. Then a careless global `sed` rename touched about 40 `walk.shape` lines that weren't mine, and two more edits went into undoing it.
2. **Looked up:** whether Nikaia has a capacity form. It does: `Vec(capacity: n)`, found in `emit_core_args.nika` under #2114. I also checked whether `nikaia.proofs` belongs in the commit (it does, per the lookup's *Lowering*). The brief could have handed me both.
3. **Checks run:** two callgrind runs on the gate check (base and new), a diff of the gate output, the `bound` and `prove` filters with `--both-settings`, the `lower-std` fixpoint, pre-push, and the commit dry run. Wasted: the first build cycle (the name collision), and the probe before the build, which ran on a stale binary.
4. **One change:** builder.md could say "before adding a field to a struct, grep `^\tNAME:` inside it". Better still, fix the checker defect I filed, so a duplicate declaration is refused in seconds.
5. **The issue:**
   - `complete` for its core: cause, site, count, command and *Done when* were all right and settled the work quickly.
   - `knowledge: Measuring | the callgrind --separate-callers3 output lists each grown<i64> site as a "< ???:task_block::list::grown::<i64>'f'g'h (Nx)" line; summing the (Nx) of the lines that name the function gives its count.`
6. **Facts:**
   - `Fact: Core | a struct that declares one field twice passes check and only its struct literal draws NK1172 (or rustc NK1343 at run time); grep the struct for the field name before adding one.`
   - `Fact: Core | never rename with a global sed over walk.X in bounds_walk.nika; field names like shape, kept and answers are already used hundreds of times.`
7. **Work area: Measuring / allocation sites**
   - `Fact: Measuring | key files: crates/nikaia-std/src/compiler/bounds_walk.nika (bounding_asked, bounding_shape_key at about line 2160; BoundsWalk.asked_shape and asked_fresh are the reused lists).`
   - `Fact: Measuring | measure command: valgrind --tool=callgrind --separate-callers3='*list::grown*' target/fast/nikaia check --bounds scripts/gate.nika, then callgrind_annotate --tree=caller, then sum the (Nx) of the "< ???:task_block::list::grown::<i64>'" lines.`
   - `Fact: Measuring | 2026-12-06, base 0727156ad, then commit 2a5016b0 (#3332): all grown<i64> calls 35,879 then 30,673; from bounding_shape_key 5,266 then 60; Ir 842.06M then 840.77M.`
   - `Fact: Measuring | the next sites, measured on 48f0b879 plus the #3327 commit, not re-counted in this run: lg_normal_of through proofs_normal (2,073) and TermArena::read_by through push/var (1,492).`
