1. **Most cost:** working out how to name std's dependency tree in a Cargo profile entry, and then seeing that the choice was a design decision. That took several turns of reasoning before I stopped. The cold `cargo build -v` into a fresh target dir took a few minutes, and I got its redirect wrong (`2>&1 > file` sent the log to the terminal), so I had to fish it out of the saved tool output.
2. **Looked up:** ADR-002 D5–D7 (in `adr/adr-002.md`, lower case, which a first glob missed). Also where profiles are written: `Workspace::render` in `project.rs` and `cr_std_profile` in `comptime_driver.nika`. And that fcd1757c0 had already fixed std's own opt-level, with the test `std_is_compiled_optimized_in_every_build` pinning it.
3. **Checks:** `nikaia build` of the probe, which showed the generated `Cargo.toml`. `cargo build -v` of that workspace into a fresh target dir gave each crate's opt-level and showed which unmatched names Cargo warns about; it was needed, not wasted. No callgrind, since no fix was built. Wasted: none, apart from the redirect slip.
4. **Brief change:** when a later comment widens an issue (here, "std's dependencies too") without saying how, the brief should say whether that comment is a decision or a request for one.
5. **What the issue lacked:**
   - `broke I13`: the first *To build* item was already fixed by fcd1757c0 and pinned by a test. The issue was not updated after the 2026-12-19 comment.
   - `broke I6`: the open part, std's dependencies, has no decision on how to reach them (`"*"` or a list) and is not marked `no decision yet`.
   - `broke I5`: the comment's figures come from an external program (nikaia-vcf) with no probe written out.
6. Traps the next builder will meet:
   - `Fact: Core | A [profile.dev.package.X] entry in a generated Cargo.toml covers only X, not X's dependencies; "*" covers every crate that is not a workspace member, and nikaia-std and all its dependencies are non-members of a program's workspace.`
   - `Fact: Core | Cargo warns "profile package spec X did not match any packages" only for a name missing from the lockfile; one in it from another platform's or a feature's dependencies (windows-sys, rustls) does not warn.`
7. Work area: build profiles.
   - `Fact: Build profiles | Program profiles: crates/orchestrator/src/project.rs Workspace::render (Rust); comptime_driver.nika's cr_std_profile and CR_DEPENDENCY_PROFILE must match it so std is compiled once in the shared target dir.`
   - `Fact: Build profiles | Measure each crate's opt-level by running cargo build -v in target/nikaia/build with a fresh --target-dir and grepping each crate's opt-level= flag; on 2026-12-19 (develop 862f29302) nikaia_std was at 3 and its 70 other dependency crates at 0.`
