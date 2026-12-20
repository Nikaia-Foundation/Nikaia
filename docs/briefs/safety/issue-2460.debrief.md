1. **Most time:** the issue's own probe, `nikaia check project_drive.nika`. It passed the 120 s tool timeout and had to finish in the background. Second was tracing where each root comes from, across project_drive.nika, project.rs, cache.rs and fs.rs, to show that all three items need Rust or a missing form.
2. **What I looked up that the brief could have handed me:**
   - ADR-108 D2: `fs::copy` takes one root for both names.
   - The store's entry sits under `user_cache_dir`, outside the target directory.
   - `make_cargo` in Rust picks `--target-dir`.
   - `ProjectDriveHost` and its Rust implementation in project.rs.
   - Manifests are parsed only in Rust (`Manifest::read`, the `toml` crate).
3. **Checks:** the NK1308 check was needed. So were the two-root `fs::copy` probe and the `fs::set_permissions` probe. My first run of both probes was wasted, because I left out `use std::fs` (NK1117). I did no builds and no tests, since nothing was committed.
4. **One change:** a decision that says "through a root on X" should come with a probe that runs at run time (`nikaia run`), not only `check`. The issue's claim rested on a probe from 7af31096 that only `check`ed, and `Checked` hid the "leaves the root" failure.
5. **What the issue lacked:**
   - `wrong I7`: the plan to copy through a root on the target directory assumes the copy's source lies under that root. It lies in the user cache.
   - `rules-gap`: items 7 and 8 lean on Rust-implemented hosts and on Rust TOML parsing, and the issue does not say whether new Rust is allowed. I wrote `broke I4` in the report without checking that I4 is the rule for this, so the label may be wrong.
   - `knowledge: Core | std has no permission setter and no copy across two roots, so a file can only move between roots by read and write, and an executable loses its mode.`
6. **Traps:**
   - `Fact: Core | `nikaia check crates/nikaia-std/src/compiler/project_drive.nika` runs past 120 s; run it with run_in_background.`
   - `Fact: Probes | A probe file needs `use std::fs` (NK1117), and `check` passing a `fs::Root::Dir` call proves nothing about run time; `run` it with real paths.`
   - `Fact: Core | Nikaia has no TOML reader: a `nikaia.toml` reaches Nikaia only as `ManifestItem`s parsed by Rust (`crates/nikaia/src/manifest.rs`).`
