Result: done
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_let_of_a_cut_of_a_lent_bytes_only_read_is_a_view.nika tests/compiler/tests/a_let_of_a_cut_of_a_lent_bytes_only_read_is_a_view.stdout
Commit: A let of a cut of a lent Bytes, only read, is a view, not a copy
Body: The checker handed a `let r = b[s..<e]` over (hands_over -> a_text_bytes_kept), so the cut was marked kept and, with no owner to count on a lent `&[u8]` parameter, lowered as `&Bytes::from(index::get(..))`. check_core_stmt now treats an immutable, untyped, single-name `let` of a cut of a lent `Bytes` parameter (neither `mut` nor kept, read off the ledger as emit_cut_has_an_owner does) or of a name such a `let` bound (new fact `lent_cut_names`) as a view: nothing handed over, lowered `&index::get(..)`. The name's type was already a view, so keeping it is still NK1102/NK1104 (unchanged); a cut of such a name kept is copied (`a_text_bytes_kept` no longer counts it, the name has no owner). Cuts of owned locals, fields and `keep` parameters are unchanged (still counted). Measured: nikaia-vcf (benches/vcf, 100,000 records from vcf.nika --input 100000, opt-level 3, io blocking), callgrind whole process: 88,188,712 Ir at 4cf2da5a9 ($NIKAIA_OLD) -> 62,302,197 Ir with this change (-29.4 %), same nine counts (stats md5 fdcc36e2); line 166 now lowers `let r = &nikaia_std::index::get(&b, ..)`.
Fixes: #4144
Tests: new tests/compiler/tests/a_let_of_a_cut_of_a_lent_bytes_only_read_is_a_view (both settings) passes; on $NIKAIA_OLD it printed `copies in via_let: 1`; nikaia test --filter cut / bytes / Bytes: 64 and 73 passed, none failed; probes of read-twice, cut-of-cut, kept-by-clone, owned local and text-bytes cuts give the old outputs; refusals of `return r`, `all.push(r)`, `keeper(r)` unchanged
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `let` bound to a cut of a lent `Bytes` that is only read is a view of the run, as the cut passed directly is, not a copy: nikaia-vcf counts 29 % fewer instructions (#4144).
Issue: complete
Owner: none
Comment: #4145 nikaia-vcf at 100,000 records: 88,188,712 -> 62,302,197 Ir after the fix for #4144 (the `let r = b[ref_s..<ref_e]` copy gone); the vcf.nikaia row of benches/perf.baseline can be lowered by the driver.
Friction: none
Disk freed: probe builds in the scratchpad removed; target/nikaia-project-tests 2.4G, / 22G free, no new cache entry over 100 MB
Reviewed: 25eda0ca7ad3ef33ebe865d9956532779a9144dcdbaac574f64d04ccfeb7bb86
Pushed: local b3974f9ce3d16ba0da9510407ab69c2b48366024
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
