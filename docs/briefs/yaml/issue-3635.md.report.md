Result: done
Files: crates/nikaia-std/src/compiler/ledger_ops.nika crates/nikaia-std/src/compiler/lowered/ledger_ops.rs crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/lends.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered/lends.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/lib.rs crates/nikaia-std/src/text.nika crates/nikaia-std/src/text.rs crates/nikaia-std/std.contracts tests/compiler/tests/a_library_lends_a_generic_parameter_it_only_reads.nika tests/compiler/tests/a_library_lends_a_generic_parameter_it_only_reads.stdout tests/compiler/tests/text_decoded_by_a_rule.nika tests/compiler/tests/text_decoded_by_a_rule.stdout
Commit: A library function lends a type-variable parameter its ledger does not keep (ADR-094 D2); text::decoded back
Body: Option A of the issue (ADR-094 D2, ADR-views-v4 D2, ADR-text-representation-v2 D2): the ledger records lending by what `keeps` does not name, so `lends_with` (lends.nika) lends a library free function's plain type-variable parameter and `check_arguments` writes the `&` at the call, as text.rs's `rule: &R` takes it. Hand entries of std.contracts whose Rust takes a `T` whole get `keeps` (owner, 2026-12-12): kind::hand value, Wide::of value, Wide::product a b, Wide::from_halves high, SharedMut::supervised policy, SharedMut::any_order value, supervisor::child policy, simd::select a b; a scan of every std.contracts fn entry without a receiver for a by-value type-variable parameter found exactly these (methods are not affected), and the other .contracts files are generated from Nikaia. Second defect, fixed here: `absorb_into` (ledger_ops.nika) left a bound list unqualified, so text.nika's `[R: Decode]` never matched `[R: text::Decode]`. text::Decode, text::Piece, text::decoded and text_decoded_by_a_rule come back from d4bb66985; decoded's entry now says `rule: R` as inferred.
Fixes: #3635
Pushed: local 11187fca724e0b48898084a6efc717372c1dcd2d
Tests: contracts:: 58 passed (the shipped-ledger test red before the bound fix); text_decoded_by_a_rule NK1343 "mismatched types" on a build with lends.nika and check_arguments.nika at HEAD, prints its .stdout with the fix; a_library_lends_a_generic_parameter_it_only_reads new (passes on HEAD's binary too: between packages it already worked); 45 tests using Wide, simd::select, supervisor, SharedMut, any_order, kind green; clippy, fmt, pre-push (expectations 819) green
Gate: green
Deviation: the bound-qualification fix and the lending fix are one commit, since commit.nika requires lowered.rs's digest with every lowered file
Found: none
Needs: none
Changelog: A generic `std` function written in Nikaia lends a parameter it only reads: `text::decoded(raw, rule)` builds, and the caller keeps `rule`.
Issue: complete
Owner: none
Comment: #3647 the hand entries checked for #3635 were every std.contracts fn without a receiver that takes a type-variable parameter by value: kind::hand, Wide::of, Wide::product, Wide::from_halves, SharedMut::supervised, SharedMut::any_order, supervisor::child, simd::select; each now has `keeps` for it.
Friction: HEAD's $NIKAIA_OLD embeds HEAD's std.contracts, so it cannot serve as the before-run of a std-ledger change; the before-run cost an extra lower-std and build with the fix taken out
Disk freed: none (target/nikaia-project-tests 4.1G, disk 6.6G free, no new entry over 100 MB)
Reviewed: e8027688a820dabebcbeb622ed4f4f8ef0433f90a41bcf8dc9f9ca98b9476420
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
