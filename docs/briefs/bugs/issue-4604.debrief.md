1. **Most cost**: four build and lowering cycles, one per late finding: `?.`, `?? null`, and sorted sets losing the owned text of `set.first() ?? ""`. A pre-push run (over 10 minutes) then went red on one digest. The interruption also killed the first cycle.
2. **Looked up**: which facts mark a read as a view (`read_a_map`, `map_read_sites`, `list_ends`, `lent_ends`, `map_gets`, `map_views`), and how narrowing sees such a name.
3. **Checks**: about 60 probe programs on the old and new binaries, the lowering fixpoint, clippy, warnings, pre-push and 11 test filters. The filters were mostly wasted, since pre-push's expectations had already covered most of them. I did not rerun the whole pre-push after the digest fix, only `lowered-digest` and its test.
4. **One change**: have builder.md give the `lower_mine.nika` cycle as a ready command for a tree with another agent's draft, including copying every `lowered.rs` index it names.
5. **Issue**:
   - `broke I7`: the cause was only suspected, and the failing neighbours (`?.first()`, `if` arms, `?? null`, sorted sets) were not named.
   - `knowledge: Lowering and lower-std | A name bound to a map's or a list's read is an Option<&T> below and is marked in flow.map_views.`
6. **Traps**:
   - `Fact: Lowering and lower-std | When a compiler change moves a file of packages/logic, copy lowered/logic/lowered.rs from target/lower-mine as well as lowered.rs, or lowered-digest turns red.`
   - `Fact: Lowering and lower-std | set.first() ?? "" on a BTreeSet makes text of its own while a list's is a view, so putting a set's end into list_ends breaks programs that move the set afterwards.`
   - `Fact: Probes | Generate a known defect's .stderr in a scratch project with the file under tests/, since nikaia check inside tests/compiler reads the sibling files.`
7. **Same area next**:
   - `Fact: Views of container reads | Start in check_core_stmt_let (of_a_map), a_map_read_kept in check_reads.nika and check_narrow_as_proved; run each probe with get(0), first() and m[k] side by side.`
   - `Fact: Views of container reads | Text read past ?? return and then kept is still NK1343 for get, first and, except in a typed let, m[k] (2026-12-27, 70e3a518).`
