1. **What cost the most:** writing the test. To swap one function I edited the file with a Python slice, and it garbled the whole file, so I had to rewrite it. After that I hit two NK2105 errors: `trace` was moved into a tuple and then used again. Before that, I spent turns working out how the build-time run can reach a dependency's root directory (`Parsed` had no package directory) and getting the Rust host signatures right (E0782 and E0308).
2. **What I had to look up:** ADR-321 D8 and ADR-286 D25/D26. I also had to find:
   - that a fetched package's ledger is never rewritten (`project_drive.nika`, `fetched == null`);
   - that a package's files are only `root/src/*.nika`;
   - how a by-version dependency can be faked offline (`[patch.crates-io]` plus `CARGO_NET_OFFLINE`).
3. **Checks:**
   - Run: the new test (normal and `--both-settings`, plus once on the old binary, where it failed), the by-version and comptime-value tests, clippy, fmt, the lower-std fixpoint and pre-push.
   - Wasted: `cargo test --lib comptime_run:: modules::`. Those modules have no unit tests, and my first call with two filters ran nothing.
4. **One change that would save the most:** builder.md should say to rewrite test files whole with Write and never patch them with a script slice.
5. **What the issue lacked:**
   - `knowledge: Ledger and bounds proofs | a by-version dependency is simulated offline with a [patch.crates-io] path in app/.cargo/config.toml and CARGO_NET_OFFLINE=true, and its shipped nikaia.contracts is kept as published (ADR-286 D25).`
   - `rules-gap`: item 4b ("a ledger and no sources") is already refused by ADR-286 D26 and by the "no `.nika` files" refusal. A ruled-out-paths line would have struck it before the build started.
6. **Traps:**
   - Fact: Core | A `String` handed to `process::run`'s `env:` tuple is moved, so `.clone()` it if the function uses it again.
   - Fact: Core | Parsed files carry only `package`; a host that needs the package's directory reads `package_root`, which this run added and `parse_unit` sets to `path.parent().parent()`.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | The shipped-versus-derived check is `comptime_shipped_disagreement` in `comptime_tree.nika`. The host side is `ComputeHost::shipped` in `comptime_run.rs`, and `value_key` digests each package's shipped ledger (2026-11-22, bf9dd47d).
   - Fact: Ledger and bounds proofs | `NIKAIA_WRAPPER_TRACE` prints "`<pkg>` derived for a build-time run" once per derivation. A cached second build prints none, so a test can count derivations with it (2026-11-22, bf9dd47d).
