1. **Most time:** waiting on builds and tests. Each full `lower-std` after a change to the binary or `lib.rs` re-lowered all 286+31 files, and I ran it about 5 times. `it sysroot::` took 12.5 minutes. One wait call timed out because `| grep | head` held the output back until the end.
2. **Looked up:** how a contract describes `&str` (`ref String`) and throws (`throws=[...]`, no `throws` in the signature). Also that `project_members_own_rust` sets `public = true` for `pub = false` entries (D26), and that `crate::ast` re-exports the compiler's `ast`. And that a single-file `nikaia check` applies none of the manifest's own-Rust heads.
3. **Checks:** `lower-std` run three times (to write, for the fixpoint, for cache reuse), clippy for both crates, `cargo fmt`, `nikaia fmt` on copies, `pre-push`, the unit and `it` `sysroot::` tests, and `self_hosting_share`. Wasted: one clippy round on the wrapper-module attempt (`mod lowered { use crate::*; ... }` draws "ambiguous import visibility"), and the probes run on the old binary first.
4. **Biggest saving:** the brief should carry a feasibility probe per *To build* item, run before the block is filed. The gaps in items 3–5 showed up in minutes of probing, after item 1's long cycles.
5. **What the issue lacked:**
   - `broke I3`: item 3's "users change only in spelling" ignores `Parsed`'s `Mutex`/`OnceLock` fields; a `Locked` field lowers to `nikaia_std::lock::Crossing`, and nothing holds a `OnceLock`.
   - `rules-gap`: items 3–4 assume `crates/nikaia`'s Nikaia can name the compiler package's Nikaia, which no ADR builds.
   - `rules-gap`: item 5's five-function facade does not cover what 208 test files name.
   - `knowledge: Lowering | crates/nikaia includes its lowered.rs at the crate root; a wrapper module draws "ambiguous import visibility", so lowered lints go in lib.rs's crate-level #![allow].`
6. Facts for the next builder:
   - `Fact: Lowering | A described contract writes a Rust &str parameter as ref String, and a throwing function lists throws = [..] with no throws in its signature text (else NK1104).`
   - `Fact: Core | Any change to crates/nikaia's Rust changes the compiler identity, so the next lower-std re-lowers all 286+31 files (several minutes); batch Rust edits before one cycle.`
   - `Fact: Lowering | A Nikaia record with a HashMap field lowers generic over a seed (Struct<__S0>) and derives DeepSize, so every field type must implement DeepSize.`
7. Facts for the self-hosting area:
   - `Fact: Self-hosting moves | crates/nikaia/src/nikaia.toml with described = "../contracts/crate.contracts" makes lower-std lower crates/nikaia/src/*.nika (sysroot_toolchain_packages; own-Rust heads in sysroot.rs lower_package_in_book), commit 798bb4fb8, 2026-12-19.`
   - `Fact: Self-hosting moves | it sysroot:: (14 tests, including the drift test over the three packages) took 753 s at --profile fast, 2026-12-19, commit 798bb4fb8.`
