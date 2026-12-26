Result: done
Files: .github/workflows/suite.yml
Commit: CI: the incremental build cache is keyed on rustc -V
Body: suite.yml's build job keyed "Restore the build of an earlier commit" and "Save the build for the next commit" on `cargo-incr-<hash(Cargo.lock, rust-toolchain.toml)>-<sha>` with a bare `cargo-incr-` fallback; rust-toolchain.toml says `channel = "stable"`, so a runner image's rustc change (1.99.1 / 1.100.0 on 2026-11-20) kept the key and one tree took both builds (2612 MB -> 7004 MB). The step that names `rustc -V` (id rlib-key, renamed "Name the rustc of this runner") moves before the first restore, and the key and both restore keys now hold it: `cargo-incr-<rustc>-<hash>-<sha>`, no fallback across versions. The date step still reads the sha as the key's last `-` part. The arm64-eviction hypothesis was not checked (no GitHub access); the fix removes its cause either way.
Fixes: #2614
Tests: YAML parses (python yaml.safe_load); pre-push green (index, fmt, adr-refs, badges, version); no compiler code changed, no build or test needed; the effect shows only on Actions (first develop run after a rustc change saves a fresh, about 1.3 GB tree)
Gate: green
Deviation: no tests/compiler/tests test: a workflow's cache key is not observable from a Nikaia program and no check reads suite.yml; the check is the Actions log of the next develop run (key `Linux-cargo-incr-rustc-1...-<hash>-<sha>`, entry size near 1.3-2.6 GB)
Found: none
Needs: none
Changelog: CI: the incremental build cache carries the runner's rustc version in its key, so a toolchain change starts a fresh tree instead of growing one to 7 GB
Issue: broke I9: the cache sizes and the eviction check need the caches API (`gh api .../actions/caches`), which a builder has no access to
Comment: #2614 after the next develop push, list `gh api repos/Nikaia-Foundation/Nikaia/actions/caches` and delete the old `Linux-cargo-incr-<hash>-*` entries (7 GB) so they stop evicting the arm64 ones before they age out
Friction: none
Disk freed: none
Reviewed: 454a52e913f2f86a474f33c4eb73742fa0fee74bae0cf38154d4546c035dddc7
Pushed: local f3a7111c42ff490761718386abcbe3f686dc4848
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-29: auto-accepted (Result/Deviation as written)
