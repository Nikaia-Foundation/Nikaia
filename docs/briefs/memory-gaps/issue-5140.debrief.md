1. **Cost:** build cycles of 13 to 20 minutes beside the driver's own checks. After those, a late regression from my same-block exemption (`views_mut_parameter_source_after_target`, NK1343), which forced another change and cycle, and merging my edits back by hand after `nikaia fmt`.
2. **Looked up:** where the keep plan is made (`buffers.nika`: `BufferWalk`, `flow_into`, `field_origins`, `struct_made_by`), that `for` lending is decided separately in `check_takes.nika`, and ADR-tether-v1 D9/D10/D12 with ADR-views-v5 D5/D9/D34.
3. **Checks:** `lower-std` to its fixpoint, probes on old and new binary, new tests with `--both-settings`, 15 name filters, `it` keep/buffers/tether (171 passed), clippy, fmt, pre-push and the commit dry run. The broad `with_` filter was mostly wasted: 3 of 216 hit the 300 s limit under load, and each passed alone. The other wide filters overlapped, but the touched tests did find the regression.
4. **One change:** have the brief name the test families to run right after the first build (here `views_`, `keep`, `lent`), so a regression shows before the last cycle.
5. **Issue lacked:**
   - `wrong I7`: the cause is in `buffers.nika` (`field_origins`, `struct_made_by`), not `tether.nika`, and the `for` case has a second cause in `check_takes.nika`.
   - `knowledge: Lowering | A list is dropped after a struct declared later in the same block, so a same-block lend into a list needs the keep too.`
6. **Traps:**
   - `Fact: Core | nikaia fmt rewrites lines of check_takes.nika (86) and buffers.nika (49) that were not clean at 1ff466aab0, so format a scratch copy and take over only your own hunks.`
   - `Fact: Core | nikaia test --known moves every known test that passes out of known/, also those of other issues, so check git status and move back what is not yours.`
7. **Next builder, same area:**
   - `Fact: Views and the keep | The keep plan is in buffers.nika (flow_into, field_origins, struct_made_by, bare_structs); whether a for lends or takes its element is in check_takes.nika (a_name_handed_on) and check_core_stmt.nika (check_core_stmt_lending_fields).`
   - `Fact: Views and the keep | Still without a keep at f3651966 (2026-12-26): a local renamed by let, a struct from pop() ??, an element of an inner list, and a struct with a Shared field; the probes are in the Found: lines of the #5140 report.`
   - `Fact: Views and the keep | Touched tests: nikaia test --both-settings --project tests/compiler --filter keep (346 tests), then lent (252) and view (509), counted 2026-12-26 on the build of f3651966.`
