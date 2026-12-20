Result: done
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/check_keep_marks.nika crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/keeps.rs crates/nikaia-std/src/compiler/lowered/check_keep_marks.rs crates/nikaia-std/src/compiler/lowered/emit_function.rs tests/compiler/tests/bytes_a_kept_cut_of_a_plain_parameter_keeps_the_file_mapped.nika tests/compiler/tests/bytes_a_kept_cut_of_a_plain_parameter_keeps_the_file_mapped.stdout tests/compiler/tests/bytes_a_kept_cut_of_a_keep_parameter_keeps_the_file_mapped.nika tests/compiler/tests/bytes_a_kept_cut_of_a_keep_parameter_keeps_the_file_mapped.stdout
Commit: A plain Bytes parameter kept only through a cut or clone is taken as a kept ref Bytes, and shares its owner
Body: Probe on HEAD 33ced1dba: `fn from_param(b: Bytes, mut out: Vec[Bytes]) { out.push(b[0..<2]) }` lowered to `b: &[u8]` with `Bytes::from(get(&b, 0..2))` (a copy), `clone_plain` to `b.copy_of()` on `&[u8]`, and `keep_cut(keep b: Bytes, ..)` warned NK1334 and copied. The supervisor's decision on #2367 (ADR-views-3 D15, ADR-373 D4) says all three take `&Bytes` and share the owner. Cause traced: `cloned_keeps` (keeps.nika `keeps_uses_of`) held only `a.ty.is_view` parameters, and `keeps_its_bytes` needs a view in the signature. Fix: `cloned_keeps` also holds plain non-`mut` `Bytes` parameters (`keep` or not); when one ends up kept, the walk runs again without them, and a parameter kept only through cuts or clones is `KeepsFound.counted`, out of `uses.kept`; `keeps_infer` then, unless a callee keeps it whole, names it in `keeps` and rewrites its ledger type to `ref Bytes`, so `keeps_its_bytes` holds, callers lend it (no NK2105) and pass `&*kept(&b)`. emit_function.nika writes a parameter the ledger lends as a view as one (`&Bytes`). check_keep_marks.nika's NK2302 site finder also looks at `counted`. Now: `fn from_param(b: &Bytes, ..) { out.push(b.cut(0..2)); }`, `clone_plain(b: &Bytes)` with `b.copy_of()` (a count on `Bytes`), `keep_cut(b: &Bytes)` with no NK1334. `out.push(b)` of the whole stays by value. In a file that writes `keep`, an unmarked plain `b: Bytes` kept through a cut now draws NK2302, as `ref Bytes` already did.
Fixes: #2367
Tests: new bytes_a_kept_cut_of_a_plain_parameter_keeps_the_file_mapped and bytes_a_kept_cut_of_a_keep_parameter_keeps_the_file_mapped fail on the unfixed binary (`mapped: 0` for `mapped: 1`, and two NK1334 warnings) and pass on the new one; `nikaia test --both-settings --filter` bytes_ (30), keep (112), views_bytes, views_a_bytes, views_call_slice, views_view_result, views_a_call_s_view, par_pieces, a_function_type_lends all green; lower-std fixpoint clean (only my lowered files change); cargo clippy --all-targets -D warnings clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A plain `b: Bytes` parameter that keeps only a cut or a clone of `b` now takes the `Bytes` with its owner, the way `ref Bytes` does: the cut or clone shares the owner instead of copying, the caller can still use `b`, and `keep b: Bytes` kept this way no longer warns NK1334 (ADR-views-3 D15, ADR-373 D4).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 2.1G, disk 6.0G free, no new entry over 100 MB)
Reviewed: e9ee492854ed5c8307737c8debff6cf34a14f75961a3a382b1c3cdd152892844
Pushed: local 9fb8ae81244a3b1cf0621e7f992bef7a06a5f35c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
