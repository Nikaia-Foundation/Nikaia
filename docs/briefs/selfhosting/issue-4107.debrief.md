1. **Most turns:** tracing where a description's tables end up (`project_members_foreign_of` → `read_beside` → `contracts_read_beside` → `ledger::read` → `absorb_into`). Probing why item 3 cannot work as written cost turns too: an edited description gives no NK2505.
2. **Looked up:** that NK2504 is raised in Rust (`foreign.rs` `check`, fed by `Seen::Path` from `foreign.nika`); that NK2505 hashes only `.derived` `[sources]`; that `use crate::Item` is NK1337; and how a scratch-project test builds a Rust crate plus `.derived` (I copied the shape of an existing describe test).
3. **Checks run:**
   - Old-binary probe matrix (found the fail-open impl/bound walk);
   - the fails-before run of both tests;
   - `--both-settings` on five filters;
   - `project::` unit tests, clippy, cargo fmt, pre-push with expectations.

   None was wasted. My mistake: I added `Attribution:` after the commit, so I had to amend the message.
4. **One change:** builder.md should say that the whole report, `Attribution:` included, must be written before `commit.nika` runs, since that script reads the trailers from it.
5. **What the issue lacked:**
   - `wrong I7`: item 3 assumes the description text is hashed. Only the Rust sources are, so an edited trait entry draws no NK2505.
   - `wrong I4`: the Done-when check `use shapes::Area` is NK1337 by design. The trait has to be named in an impl or a bound.
   - `broke I7`: it did not say that impl trait names and generic bounds were never walked, so an undescribed crate's trait passed. That is a fail-open hole the probe matrix found.
   - `knowledge: Core | NK2504/NK2505 are reported by Rust foreign::check from names that foreign.nika's item_names collects.`
6. **Traps:**
   - Fact: Core | commit.nika reads `Attribution:` from the report when it commits, so a report finished after the commit gives a commit with no trailers.
   - Fact: Lowering | `lower-std` also rewrites `crates/nikaia-compiler/src/nikaia.proofs`, and it belongs in `Files:` beside the lowered `.rs`.
7. **Next builder in this area:**
   - Fact: Crate descriptions | the files are `ledger.nika` (read, `function_key`), `ledger_text.nika` (render), `ledger_ops.nika` `absorb_into` (merge), `foreign.nika` (walk, `foreign_traits_refused`) and `project.rs` `foreign_check`; tests `a_described_rust_trait_is_read` / `an_undescribed_rust_trait_is_refused` (2026-12-19, ae83129f).
   - Fact: Crate descriptions | an unknown key makes `ledger::read` refuse, and the crate is then silently counted as undescribed, so every new key needs read, render and merge together (2026-12-19, ae83129f).
