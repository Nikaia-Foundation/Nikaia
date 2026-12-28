Result: done
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_u64_product_of_two_u32_values_is_proved.nika tests/compiler/tests/a_u64_product_of_two_u32_values_is_proved.stdout tests/compiler/tests/a_u64_product_of_two_u32_values_is_proved.bounds tests/compiler/tests/a_quotient_and_a_remainder_by_a_constant_keep_their_bounds.nika tests/compiler/tests/a_quotient_and_a_remainder_by_a_constant_keep_their_bounds.stdout tests/compiler/tests/a_quotient_and_a_remainder_by_a_constant_keep_their_bounds.bounds tests/compiler/tests/a_square_compared_bounds_its_root.nika tests/compiler/tests/a_square_compared_bounds_its_root.stdout tests/compiler/tests/a_square_compared_bounds_its_root.bounds
Commit: bounds walk: a u64 sum or product of unknowns by their intervals, a compared product as an own number
Body: WALK_VERSION 10.0 -> 10.1 (proves more only); bounding_fits_asked falls back, for a u64/usize + or *, to bounding_wide_most (each side's upper end, or its type's for a name or a conversion, combined as checked u64), so (x as u64)*(y as u64) and x*y+o+c of four u32 are proved; bounding_product makes a product compared in a condition an own number product#N (square: p >= i, p >= 0; else p >= each side where the other is >= 1), so i*i <= n / a denied i*i > n bound i; own-number names are skipped by the Kani invariants (bounding_own_name); item 2 (/ k, % k) was already built by #1631 and #3369, only pinned by a test. A first draft met type ranges inside every bounding_range and lost five proofs in packages/logic sv_sat (analyze's lits[0], chain[r]); narrowed to the u64 rule, none lost.
Fixes: #386
Tests: the 3 new tests pass --both-settings; the u64 and square tests FAIL on the unfixed compiler (the bounds_walk proofs at .bounds lines 7/11 and 10/21 checked); check --bounds on all 306 .bounds tests old vs new: no proved->checked, gains only in the new tests; lower-std fixpoint leaves lowered/logic unchanged (proof figure kept); ledgers --check: packages/logic stale, already so on the old binary
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The bounds walk proves a u64 sum or product of unsigned values from their types' ranges (`(x as u64) * (y as u64)`), and reads a compared product such as `i * i <= n` as a fact bounding `i` (#386).
Issue: fits I1-I13; item 2 was already built (#1631, #3369), so the issue's text was stale there
Owner: none
Comment: none
Friction: packages/logic's ledger is stale on develop before this change (scripts/ledgers.nika -- --check prints `packages/logic: ledger stale` on the old binary too); the sv_sat proof regression cost two 4-minute traces to find
Disk freed: none; target/nikaia-project-tests 1012M, / 27G free, no new cache entry over 100 MB
Reviewed: 7dc5e692ceb17ad873376c22b3faf5068ec0ac462f15b98baf285a98fe72749c
Pushed: local 5e75e431bf3936dcd28ac7e340954bb258ab736c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
