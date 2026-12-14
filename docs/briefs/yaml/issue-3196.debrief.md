1. **Most cost:** the NK1343 lifetime defect, a `mut` parameter writing its own text field into another field. Tracing it through `emit_how`, `stores`, `places_of` and the one-argument guard in `rsrc_call` took about 25 turns and two 10-minute cycles. Building the bench binaries with LTO (4.5 min per tag) and the 5-minute yaml package test run came next.
2. **Looked up:** that `Yaml::events` calls the tree rules (`Key`, `FlowAny`) for keys and flow items, so a separate event-only plain rule could not have removed the resolve calls. Also how `bench.nika` builds the programs, and that `stores` is held in memory only, never written to `nikaia.contracts`.
3. **Checks:** baseline and new callgrind on 4 inputs × 2 programs (needed); `tests/compiler` filters; full yaml package test (needed, it caught the `bounds` line drift); pre-push twice. Wasted: the first cycle that left caller propagation out (`both(p)`), which a probe with a caller would have caught before the build.
4. **One change:** a builder.md line saying that a package build with `opt-level = 3` and LTO costs about 4.5 min per program set. Build base and new once each, in the background, at the start, side by side.
5. **What the issue lacked:**
   - `wrong I7`: "`yaml::events` does not use the resolved kind" is half true. `leaf_event` sets `Event.text` only for `Value::Str`, so the kind decides whether `text` is null.
   - `knowledge: Probes | Yaml::events parses keys and flow items through the tree rules (Key, FlowAny), so a change to a tree rule also reaches the events.`
   - `rules-gap`: the issue's 1,029,926 calls predate #3191. At HEAD it is 920,048, already one per plain scalar in `load`.
6. Facts:
   - `Fact: Lowering | A fn that assigns a mut parameter's own view field into another of its fields (n.b = n.a) records the self-store n:n in stores since ea323aa9, which ties the fields to one lifetime 'a.`
   - `Fact: Lowering | rsrc_call passes a callee's stores on for one argument only when the callee is the unit's own; library callees still need args.len() > 1.`
   - `Fact: Core | packages/yaml/tests/bounds.stdout holds line numbers of src/main.nika, so any edit that shifts lines needs a re-record (--bless, check that only the numbers moved).`
7. Work-area facts (yaml bench):
   - `Fact: yaml bench | Build events and load alone with a nikaia.toml naming yaml by path, opt-level 3, lto, codegen-units 1, RUSTFLAGS='-C overflow-checks=off' (about 4.5 min per pair), then valgrind --tool=callgrind on target/yaml-bench/inputs/*.yaml.`
   - `Fact: yaml bench | 2026-12-12 at 16688fe2, checks off: events large 2,225.7 M (2,314.3 before), load large 3,862.0 M (3,874.0 before); 920,048 plain scalars on large.`
   - `Fact: yaml bench | With LTO, plain_kind is inlined into tags_fit; count resolutions by is_int's callers (883,422x on large).`
