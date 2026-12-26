Result: partial
Files: crates/nikaia-std/src/compiler/bounds_rules.nika crates/nikaia-std/src/compiler/lowered/bounds_rules.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_map_field_of_positions_bounds_its_values_by_a_list_field.nika tests/compiler/tests/a_map_field_of_positions_bounds_its_values_by_a_list_field.stdout tests/compiler/tests/a_map_field_of_positions_bounds_its_values_by_a_list_field.bounds
Commit: bounds walk: a map field of whole numbers gets an index rule bounded by another field's length (D5)
Part: #3269
Body: rules_candidates admits BTreeMap/HashMap fields with a whole-number value; it finds `index` (map values in 0..len(list)) when every insert puts a position of the list (rules_at_call: a 2-argument insert is checked through its value, fail-closed list rules_keeps_map for the other methods), and a fresh map counts as empty (rules_shape); rules_read_base reads `m.get(k) ?? return` as an element read of m; map fields stay out of the length rules (only_lists), because otherwise TermArena lost its var_names/var_nodes length rule; sv_simplex now proves 3 more sites (rb_has/rb_val, pushed together with rb_at, sv_simplex.nika 731-733).
Tests: new tests/compiler/tests/a_map_field_of_positions_bounds_its_values_by_a_list_field (line 32 `self.xs[v]` proved) is green under --both-settings and failed on the unfixed binary 4a6537d0387e ("2 indexes, 0 proved"); touched filters map/position/index/length/rule are green under --both-settings; lower-std fixpoint holds
Gate: green
Deviation: none
Found: bounds walk keeps no fact for a value taken out of an optional after a null guard, a decision gap with no decision yet: probe `use std::collections` / `struct Tab { xs: Vec[i64], of: collections::BTreeMap[i64, i64], }` / `impl Tab { fn add(ref mut self, x: i64) -> i64 { let v = self.xs.len(); self.xs.push(x); return v } fn col(ref mut self, c: i64) -> i64 { let known: i64? = self.of.get(c); if known != null { return known ?? 0 }; let v = self.add(c); self.of.insert(c, v); return v } fn use_col(ref mut self) -> i64 { let v = self.col(3); return self.xs[v] } }` / `fn main() throws { let mut t = Tab { xs: [], of: collections::BTreeMap() }; println(f"{t.use_col()}") }`, run with `target/fast/nikaia check --bounds` on HEAD plus this commit, gives `23 self.xs[v] checked: a value a call returns, with no bound found against a length`. It should give `proved` (ADR-prover-found-facts-v1 D5: the map's values are in bound). Writing `self.of.get(c) ?? return ...` instead is proved since this commit. The walk's reason for `known ?? 0` is "a value taken out of an optional with `??`, of which the walk keeps no fact: no decision yet" (bounds_reasons.nika:458). Suspected place: bounds_rules.nika rules_read_base / bounding_* has no null-guard fact; settled by a decision on null-guard facts. This is sv_simplex form_var 688-691's shape.
Needs: supervisor decision
Changelog: Bounds walk: a map field whose values are positions of a list field (every insert puts a position of it) now bounds a `m.get(k) ?? return` read as an index of that list (ADR-prover-found-facts-v1 D5).
Issue: met I5/I7 for the D5 rule itself; the issue's probe needs a second gap (the `if known != null { return known ?? 0 }` shape, an undecided `??` fact) that the issue does not name; the issue's sv_simplex 866-899 sites are D11 parameter sites ("a parameter whose callers do not prove a bound"), not map sites
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 2.0G, / 6.2G free, no new entry over 100 MB)
Reviewed: 19abea1ebb2e3d02116a9bc84e18f8ff4a1b9336f1da0561bb2d2a41feb06be1
Pushed: local 9b837f83c6943dd750a02874018faa9cef1bd9dd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-07: accepted; D5 map rule pushed, null-guard ?? gap decided and filed as #3449, #3269 closed
