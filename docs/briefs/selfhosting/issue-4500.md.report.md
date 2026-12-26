Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/contracts_core.nika docs/warnings.baseline tests/compiler/tests/a_match_binding_of_a_lent_enum_is_returned_as_a_field_read.nika tests/compiler/tests/a_match_binding_of_a_lent_enum_is_returned_as_a_field_read.stdout
Commit: A match binding of a lent enum is returned as a field read of a lent struct is, and contracts_sync_from returns its binding
Body: text_tiers: `=> return a` in an arm now hands its value back as `return a;` does (tier_return sets tail_back); a match over a lent subject (ref enum parameter, field of a lent struct) lends the String parts its pattern binds, positional or named (bind_lent_payloads, payload_text, lend_a_payload); tier_beside_fields also publishes each pub enum's variant parts as `Enum::Variant`, so an enum another file declares (contracts_core's Sync, in ty.nika) is seen too. contracts_sync_from drops `ref` from its result (lowered Option<&str> unchanged); its NK1261 drops to 0 in the census.
Fixes: #4500
Tests: new a_match_binding_of_a_lent_enum_is_returned_as_a_field_read (prints x none x y z; on the unfixed binary fba491cb5dc4 4 NK1104 at lines 24 31 39 48); filters a_match_binding, a_lent_match_binding, a_lent_optional, a_field_of_a_lent_struct, variant, payload, enum, returned, lent all green --both-settings (205 under lent); cargo test it contracts:: 58 ok; clippy clean; pre-push green incl. expectations (977)
Gate: green
Deviation: none
Found: `struct Holder { name: String }` `fn field(h: ref Holder) -> String { let n = h.name; return n }` `fn main() throws { let mut s = String(); s.push_str("x"); let c = Holder { name: s }; println(field(c)) }` draws NK1104 "You're returning a view of a `String`, but the function is declared to return a `String` of its own" on HEAD with this fix, where `return h.name` is accepted and prints x (the #4500 decision: a field read of a lent struct is returned as a view); suspected: text_tiers.nika's let binding (the TierLocal built near `let mut of = tier_struct_of(value, ...)`) does not set `lent` for a field read under a lent root, settled by setting it and rerunning this probe
Needs: none
Changelog: A binding of a match over a lent enum is returned like a field read of a lent struct: `E::V(name) => return name` under `-> String?` compiles (positional or named parts, an arm's `return` or the match's value, an enum of another file), no longer NK1104 (#4500)
Issue: complete; the driver's I9 note was wrong, the issue holds To build; the cause had three parts the issue did not name (an arm's `return` lost the tail, payload bindings were never lent, enums of another file were unknown to the tier pass)
Owner: none
Comment: #4394 the result half is closed by the fix for #4500: contracts_sync_from now returns `String?` with `return name`
Friction: lower-std writes nothing when one file is refused, so the contracts_core signature change (refused by the old binary) had to be reverted for one cycle to lower the tier fix, then reapplied; warnings.nika --update on one compiler file lowers the census for all 286 (308 lines of NK1261 drift already at 0 on HEAD fba491cb5, e.g. assets.nika 0 against census 4), so only my file's line was kept
Disk freed: none; target/nikaia-project-tests 3.0G, / 9.7G free (86%), no new cache entry over 100 MB
Reviewed: 5c987cbeff4721c78d1a6ca169441286c1b490eea75b1ae08eaaae9bc626170f
Pushed: local fb41ebd579a48cc066bfc69cb7a5277726085328
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
