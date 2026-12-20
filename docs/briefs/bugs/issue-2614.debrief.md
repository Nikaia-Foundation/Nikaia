1. **Most cost:** a failed edit script. I assumed both "Name the program std" steps in `suite.yml` were identical and asserted `count==2`, but the test job's copy has an `if:` and a block `run:`. One turn was lost re-reading and rerunning it.
2. **Looked up:** where the build job's rustc-naming step sits (line 166, after the restore it now has to come before). I also checked that the date step reads the sha as the key's last `-` part, so a longer key doesn't break it. The issue named the file and key but not the step order.
3. **Checks run:** YAML parse, pre-push (staged), and a grep for anything that refers to the step by name or reads `suite.yml` (only `drive_docs` mentions `.github/workflows`). Wasted: the binary-age check (I built and ran nothing from the compiler), and the brief's cargo build/fmt/clippy steps, which I skipped because they don't apply to a YAML-only change.
4. **Change to save the most:** the brief template for a CI or workflow Found should say: no compiler build, no `tests/compiler` test; the gate is pre-push plus a YAML parse; the check is the next Actions run's log. Then the Done-when's "test that failed on the unfixed tree" isn't a forced Deviation.
5. **What the issue lacked:**
   - `broke I9`: the arm64-eviction check (`gh api .../actions/caches`) is GitHub-only, and the issue gives it to a builder with no access.
   - `rules-gap`: Done when asks for a `tests/compiler/tests/` test or a named check, and a workflow cache key has neither. No rule names what verifies a CI change.
   - `knowledge: CI and caches | in suite.yml the build job's rustc-version step (id rlib-key) ran after the incremental cache restore, so a restore key could not use it without moving the step.`
6. Facts for the next builder:
   - `Fact: CI and caches | suite.yml has two "rlib-key" steps of different form (build job: one-line run; test job: if-guarded block run), so an edit must not treat them as one string.`
   - `Fact: Core | a workflow-only change needs no cargo build or lower-std; pre-push with the file staged plus a YAML parse is the whole local gate.`
7. For the next builder in CI and caches:
   - `Fact: CI and caches | key files: .github/workflows/suite.yml jobs build (incremental cache restore/save, rlib-key, date step) and test (rlib, rustc store); rust-toolchain.toml is channel "stable".`
   - `Fact: CI and caches | since f3a7111c (2026-11-29) the incremental cache key is <os>-[ARM64-]cargo-incr-<rustc -V sanitised>-<hash(Cargo.lock, rust-toolchain.toml)>-<sha>, with no restore key across rustc versions.`
   - `Fact: CI and caches | sizes from the issue, not measured by me: 2612 MB in run 44726537733 and 7004 MB in run 44814968025 (2026-11-20); the first develop run after f3a7111c should save a tree of about 1.3-2.6 GB.`
