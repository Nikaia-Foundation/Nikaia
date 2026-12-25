1. **Most cost:** my own fixture. Its private item type set off a second defect (E0446 in build-time programs), which cost a search, a build and a second round of tests. An interruption and pre-push (over 10 minutes, most of it in the warnings check) came next.
2. **Looked up:** how a build-time program nests a package (`comptime_tree.nika`, `comptime_run.rs`), who sets `every_item_public`, and the `catch` rule for loops (ADR-loop-failure-v2 D8).
3. **Checks:** build, `lower-std`, clippy, fmt, `scripts/warnings.nika`, pre-push twice, the filters `grammar`, `comptime`, `stream_entry`, `beside_its_caller`, `a_rust_library_reads_a_stream`, and `it`.
   - Wasted: `warnings.nika` on its own, since pre-push runs it too. The first pre-push was also wasted, as it ran before the last code change.
   - The old binary's run of the rust-library test showed nothing, because the whole test package failed to build there.
4. **One change:** `builder.md` should say: run pre-push once, last, in the background with a 30-minute limit, and only after the area's whole filter (here `--filter grammar`) is green.
5. **Issue:**
   - `knowledge: Lowering | A comptime program nests each dependency package in its own pub mod, so a private type in a public interface is rustc E0446 there and not in a single file.`
   - Otherwise `complete`: its traced cause was right.
6. **Traps:**
   - `Fact: Core | A file in tests/compiler/src that does not build turns every test of the package red, so show "fails before" for a second shape with a separate small package.`
   - `Fact: Core | Running nikaia test after adding a file to tests/compiler/src rewrites tests/compiler/nikaia.contracts, nikaia.derived and nikaia.lock; commit them with the file.`
   - `Fact: Core | scripts/pre-push.nika can take over 10 minutes when compiler .nika files are staged, so run it in the background (2026-12-24, on c66ca44060 plus the #5073 changes).`
7. **Next builder, grammar streams:**
   - `Fact: Grammar streams | The walks called from another file (__nikaia_each_*, __nikaia_walk_*) are chosen by emit_stream_walks in emit_grammar.nika, from the fact grammars_entered_beside that check_program_grammars_beside fills.`
   - `Fact: Grammar streams | Check with nikaia test --project tests/compiler --filter grammar (168 passed) and --filter stream_entry (13 passed), 2026-12-24, on the tree committed as e7baed104c.`
   - `Fact: Grammar streams | Still failing on 2026-12-24 at e7baed104c: a for ... catch over a @stream walk in a function without throws (NK1343, or NK2605 from another file), and .collect() on a walk (NK1343).`
