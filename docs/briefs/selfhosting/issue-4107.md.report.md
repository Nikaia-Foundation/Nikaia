Result: done
Files: crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/ledger.nika crates/nikaia-compiler/src/ledger_ops.nika crates/nikaia-compiler/src/ledger_text.nika crates/nikaia-compiler/src/foreign.nika crates/nikaia-compiler/src/project_members.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/foreign.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/ledger_ops.rs crates/nikaia-compiler/src/lowered/ledger_text.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/project.rs tests/compiler/tests/a_described_rust_trait_is_read.nika tests/compiler/tests/a_described_rust_trait_is_read.stdout tests/compiler/tests/an_undescribed_rust_trait_is_refused.nika tests/compiler/tests/an_undescribed_rust_trait_is_refused.stdout
Commit: A crate description describes a Rust trait: supertraits, method rust/default keys, NK2504 for a trait it lacks
Body: ledger reads/renders/merges `supertraits` (Ledger.trait_supers) and fn `rust`/`default` (FnContract.rust_signature/default_body), which before made a description unreadable; foreign.nika walks impl trait names and generic bounds (before an impl or bound of an undescribed crate passed: fail-open) and foreign_traits_refused gives NK2504 for a trait the description lacks; Rust added for #557/#125: one call of foreign_traits_refused in project.rs foreign_check (plumbing)
Fixes: #4107
Tests: a_described_rust_trait_is_read, an_undescribed_rust_trait_is_refused pass --both-settings and failed on the unfixed compiler (78bfb3c194d9: no NK2505, no NK2504 x2); filters own_rust, describe, rust_owner, trait (58) green; nikaia project:: unit tests green; clippy, cargo fmt clean
Gate: green
Deviation: item 3 is built as the trait's crate source changing after review drawing NK2505 at the trait's impl, since NK2505 hashes the Rust sources (.derived), not the description text; the trait is named in an impl and a bound, not `use shapes::Area` (NK1337, `use` takes a package only)
Changelog: Rust traits in crate descriptions | A description's `[trait."crate::T"]` holds `supertraits`, its methods `rust = "<signature>"` and `default = true`; an `impl` or bound naming a trait of a described crate that the description lacks is NK2504, and of an undescribed crate too.
Issue: wrong I7: item 3 assumed a description hash; an edited fn entry in contracts gives no NK2505 today (only a changed src/lib.rs does), and the Done-when `use shapes::Area` is NK1337 by design
Friction: none
Reviewed: 9001256d7628b27c332edbe03755e39bd056920259ded7f4f0f25db6ed5b32f5
Pushed: local ae83129f5b883202ddba4cc1ecb992217d56c62c
Found: none
Needs: none
Disk freed: none (target/nikaia-project-tests 578M, / 46G free; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
