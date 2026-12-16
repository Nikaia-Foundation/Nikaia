1. **Most turns:** tracing how a `raw::` form is built end to end: contracts, the call and method checks, facts, the emitter and view_changes. Then waiting on the lower-std/build cycle and the bench builds under callgrind.
2. **Looked up:** ADR-pointers-v1 D17. Where the `raw::` entries live (`std.contracts`, not a `.nika`). The size_of commit (26cd5345) as a template. Which NK code fits a value that must be known while building (NK1305). `constant_of` and `integer_as_count` for the fold. How the map bench is built and measured, which I had to rebuild from the #3700 debrief.
3. **Checks:** the three new tests in both settings, the `pointer` and `raw` test filters, clippy, pre-push (expectations), the bench outputs against `std_map`, `--asserts` and `--bounds` old against new, and callgrind on 9 builds.
   - Wasted: one `--bless` that writes no `.stderr` for a new test, and one test run before the `.stderr` existed.
4. **One change:** a ready measure script for `benches/map` in the repository, which the #3700 debrief already asked for.
5. **What the issue lacked:**
   - `broke I5`: no NK code named for the non-constant and below-1 refusals.
   - `wrong I5`: "knuc 161.6 M against 195.8 M today"; HEAD counts 164.3 M on today's build.
   - `wrong I5`: a 16-byte static group is one byte short of the table's `[0..<mask + 17]` control-byte cut.
   - `knowledge: Core | raw::Pointer and raw::PointerMut are both NonNull<T>, so writing() is an identity, not cast_mut.`
6. **Traps:**
   - `Fact: Probes | nikaia test --bless writes no .stderr for a new test without one; write it from nikaia check output with the path rewritten to tests/NAME.nika.`
   - `Fact: Probes | unsafe { p[i] } as a block's value draws a rustc unused_parens warning (emit_core_raw_place); write unsafe { p[i] as i64 } in a test.`
   - `Fact: Core | a new raw:: function is one std.contracts entry, one check in check_core_call_named_call and one emit branch in emit_core_call_inner, keyed by the called path's node.`
7. **For the next builder in `benches/map`:**
   - `Fact: Map reference table | measure each workload in its own project with the workload written into main, [build.x86_64-linux] opt-level 3, codegen-units 1, incremental false, debug line-tables-only, NIKAIA_RUNTIME_CONFIG io-method blocking and user-pool 1, then valgrind --tool=callgrind --branch-sim=yes.`
   - `Fact: Map reference table | 2026-12-13, develop 89d3c1ad plus #3708: knuc 156,645,880 Ir, churn 16,457,159, brc 236,971,830; std 149,987,228 / 16,159,874 / 294,715,139; the nullable table before was 164,346,106 / 16,920,135 / 245,944,533.`
