1. **Cost**: waiting, not turns. The four rebuild cycles took 3 to 12 minutes each on a machine shared with the driver's check, and one check batch ran over 10 minutes. Most tokens went into reading `recursion.nika` and designing the search for parts, before the summary.
2. **Looked up**: what `method_callees` holds as a key, that `Expr::Unary { op: Neg }` wraps a negative literal, how a tuple type is stored, and which callers run `recursion_graph_of` (every build) or `recursion_over` (reports only).
3. **Checks**: `lower-std` with fixpoint, build, clippy (3 times), fmt, unproved, warnings (4 times), pre-push, `--filter _report`, the four packages, callgrind. Wasted: one clippy run before the last edit, one warnings run whose verdict I cut off with `tail`, and callgrind on `examples/hello.nika`, which does not exist.
4. **One change**: have `builder.md` say to run `unproved.nika` and `warnings.nika` right after the first green `lower-std`, before the build. Both found slips only after it, which cost one more cycle.
5. **Issue**:
   - `wrong I7`: pairs of a map already gave a part.
   - `wrong I5`: json's `value` is called at most 514 times, not 512.
   - `broke I7`: toml's `write_entry` keeps the value and only its type shrinks, so it needs a pair of measures, which the issue does not name.
   - `knowledge: Ledger and bounds proofs | recursion_graph_of runs in every build, recursion_over only for the reports, so analysis for --stack belongs in the latter.`
6. **Traps**:
   - `Fact: Core | A negative literal may parse as Expr::Unary { op: Neg } around a LitInt, so code reading constants must handle both forms.`
   - `Fact: Core | collect() after filter() on a ref list gives views; write .cloned().collect() for an owned Vec (NK1103).`
7. **Same area**:
   - `Fact: Recursion and stack reports | Key files: recursion.nika (graph, forms, choice of measure), recursion_parts.nika (what a call hands on), measures_walk.nika (whole-number measures), crates/nikaia/src/recursion_run.nika (report entry).`
   - `Fact: Recursion and stack reports | Measure with target/fast/nikaia check --stack packages/P/src/main.nika; E on 2026-12-26 at 0cd8a4af4b: json 0 of 24, toml 0 of 21, yaml 12 of 151, parser-generator 74 of 591.`
   - `Fact: Recursion and stack reports | Reasons for E seen in the bodies read on 2026-12-26 at 0cd8a4af4b: parts pushed into a mut list, lookups by name with a seen set, and drain; the Codegen group alone holds 38 of the 74 in parser-generator.`
