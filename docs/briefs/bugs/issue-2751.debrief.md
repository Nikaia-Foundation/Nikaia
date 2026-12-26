1. **Most time:** the lower-std and build cycle, about 10 minutes in the background, then a second build to check the fixpoint. The rest took a few turns. Writing the test took two tries: `fs::Scratch` is not a type name in `std::fs`, and an f-string has no `\{` escape.
2. **Looked up:** where the "has no `.nika` files" refusal lives (`project_members.nika`, found with grep). I also needed a model test that builds an app with a path dependency in a temp folder (`a_dependency_error_message_is_public.nika`). The brief could have named both.
3. **Checks:** the repro probe, the test on the old binary (fails-before), the cycle, the fixpoint, `nikaia test --filter`, pre-push and clippy. Clippy was close to wasted, since the only Rust that changed was a generated lowered file. Nothing else was wasted.
4. **One change:** in builder.md, say that clippy can be skipped when the only Rust changed is lowered output and pre-push's lowered-digest check is green.
5. **The issue:**
   - `wrong I7`: it suspected `modules.rs` `modules_package_at`; the cause was in `project_members.nika` `project_members_crate_root_of`, which turned a failed `read_dir` into `Unreadable`.
   - `broke I5`: the probe was prose, not the full `nikaia.toml` and file layout.
   - `knowledge: Core | A ProjectMembersRefusal::Unreadable prints as a raw anyhow error with a backtrace, while Refused prints as a clean refusal.`
6. **Traps:**
   - `Fact: Probes | The project-building test programs make their files with fs::scratch() plus fs::write(path, tmp, text), but fs::Scratch cannot be written as a parameter type (NK1135), so pass tmp.path().to_text() to a helper instead.`
   - `Fact: Probes | An f-string has no \{ escape (NK1184), so build TOML inline tables with string + concatenation.`
7. **Work area:**
   - `Fact: Project drive | The package refusals of a build (members, crate root, src/ checks) live in crates/nikaia-std/src/compiler/project_members.nika, and crates/nikaia/src/project.rs members_of turns them into errors through Manifests::error.`
   - `Fact: Project drive | A test of a dependency layout runs nikaia run in a temp app and prints its stderr with the temp path replaced by TMP; model: tests/compiler/tests/a_dependency_without_src_is_refused.nika (2026-11-30, 6f5941d5).`
