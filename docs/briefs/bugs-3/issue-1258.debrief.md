1. **Cost:** three build cycles where one or two would have done. I started the first before probing the neighbours (methods, `first`/`last`), and each of those turned up another cause. The `ref String?` warning also cost a second pre-push run (1018 expectation tests).
2. **Looked up:** that `map_indices` (checker facts, by the base's node) says which index reads a map, while `map_keys` has no entry for literal text keys; that `lends_in_own` decides whether an own method lends a parameter; how text length is counted (`byte_len()` and `.chars()` are refused, so my probe script was wrong twice).
3. **Checks:** both new tests on the before binary; filters `optional`, `map_read`, `list_get`, `container`, `option`, `lent_to_a` at both settings; hand probes; the `lower-std` fixpoint; clippy; pre-push twice. Wasted: the first build, the first pre-push, two runs of the probe script, and filter `option`, which repeats `optional`.
4. **One change:** in builder.md, say that for a "read handed to a parameter" defect the probe matrix covers function and method callee, literal and owned key, `get`/`[]`/`first`/`last`, and text/struct/number values, all before the first build.
5. **Issue:**
   - `wrong I9`: it asks for a `ref String?` test, which adds an NK1261 warning that the census refuses.
   - `broke I7`: it named the right function, but not why it misses the shape (a literal key has no `map_keys` entry), nor marked the cause as traced or suspected.
   - `knowledge: Lowering | facts.map_indices, keyed by the base's node, says an index reads a map; facts.map_keys has no entry for a literal text key.`
6. **Traps:**
   - `Fact: Probes | A test with a ref String? parameter draws NK1261, and pre-push's warnings step refuses it unless the census already holds it; write String? and probe the ref form by hand.`
   - `Fact: Probes | Text has no byte_len() and refuses len() and chars(); count with .bytes.len(), .scalars or .graphemes.`
   - `Fact: Probes | Probe a lent T? argument against a method as well as a function: methods go through check_core_call_on_given, functions through check_arguments.nika.`
7. **Next in this area** (no topic section named):
   - `Fact: Lowering | How an option argument is opened for a lent T? is decided in emit_core_args.nika (emit_arg_opening, emit_arg_a_map_read, emit_arg_a_held_read); at a0bfde94 (2026-12-24) Seq next/last/max on owned text still fail with NK1343.`
