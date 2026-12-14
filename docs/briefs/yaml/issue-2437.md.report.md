Result: done
Files: Cargo.toml Cargo.lock crates/unsafe/task-block/Cargo.toml crates/unsafe/task-block/Cargo.lock
Commit: Pin winnow-grammar e417f40: a stream's emitted items without a box each
Body: winnow-grammar rev 5530d09 -> e417f40 (branch stream-diagnose-on-failure, keywan-ghadami/winnow-grammar#39) in the root and task-block manifests, lockfiles updated with cargo update -p winnow-grammar -p winnow-grammar-macros -p winnow-grammar-model. The sink of a stream walk now holds emitted items in a Vec of their type instead of a Box<dyn Any + Send> each. Nothing outside generated code calls EmitSink (grep of emits.drain/set_aside/EmitSink in crates/ packages/ tests/ finds nothing); lower-std after the build changed no lowered file. Callgrind, bench settings (opt 3, lto, codegen-units 1, overflow checks off), stream program `for e in yaml::Yaml::events(input) { out.push_str(yaml::event_line(e)); out.push_str("\n") }` against `yaml::events(yaml::documents(input))`: deep.yaml 212.2M before, 188.7M after, in-memory 157.6M; scalars.yaml 132.9M before, 132.4M after, in-memory 133.0M. EmitSink::push on deep falls from 14.9M to 4.1M inclusive (drain 3.4M). Outputs byte-identical between stream and in-memory, and before and after, on small, scalars, deep and large. Before was built by the pre-pin compiler against its own sources (NIKAIA_SYSROOT on a git archive of 71a74e37), since the compiler links its own winnow-grammar into a program's build.
Fixes: #2437
Tests: cargo build --profile fast -p nikaia green; lower-std fixpoint (no lowered change); sh scripts/check-unsafe-crates.sh crates/unsafe/task-block/ green (Miri stacked and tree borrows, 28 passed each); cargo clippy --all-targets -D warnings green; nikaia test --filter stream in tests/compiler 19 passed; packages/yaml nikaia test 36 passed; pre-push green; no fails-before run (a pin change, no test added)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Nikaia pins winnow-grammar e417f40, whose stream walk keeps emitted items in a Vec of their type instead of a box each: deep.yaml's stream program falls from 212.2M to 188.7M instructions (in-memory 157.6M), with the same output
Issue: complete
Owner: none
Comment: none
Friction: scripts/check-unsafe-crates.sh failed at first with `'cargo-miri' is not installed for the toolchain 'nightly-2026-11-18'`: the pinned nightly had no miri component here; `rustup component add --toolchain nightly-2026-11-18-x86_64-unknown-linux-gnu miri rust-src` fixed it, the script could install it itself
Disk freed: scratch program builds deleted; target/nikaia-project-tests absent; / 8.0G free of 252G (80% used)
Reviewed: f087cc6e09e4a2a01f89b02f6a7c9eca45a698a9591bb320b492b3a25da4c927
Pushed: local 44024c729447b5508fa75e33e4d010bbfcae1021
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
