Result: done
Files: scripts/drive.nika docs/supervisor.md tests/compiler/tests/drive_pin.nika tests/compiler/tests/drive_pin.stdout
Commit: drive: a pinned lane's landing runs only its package and solver_/prover_; the compiler-wide checks at --handover
Body: drive_short_kind gives `pinned` to every change of a pinned lane that leaves crates/, std/ and every Cargo.toml/Cargo.lock alone (drive_pin_scope replaces drive_package_only; documentation alone stays `docs`); drive_pin_tests runs the package's nikaia test and then `nikaia test --filter solver_ --filter prover_` in tests/compiler with the pinned compiler, logging `SUITE <sha8> pinned: N passed` with both counts added; drive_handover runs, after lower-std settles in the tree worktree, the watched `it` tests (drive_watched, the list shared with drive_watch_tests) on the tree target, `nikaia test --std` and lowered_digest_names_its_set beside solver_/prover_, and any red stops the handover; the help line of the pinned lane and docs/supervisor.md say what runs at landing and what at handover. packages/logic has no lowered output in crates/, so no exception for one was added.
Fixes: #4278
Pushed: local 660e88ea4bd3934d77feb206cb7646ea6f9263fd
Tests: drive_pin (tests/compiler, target/fast/nikaia) passes after a re-record with new cases (solver tests + a brief -> pinned; std/ -> full; a Cargo.lock -> full) and the pinned green run now `6 passed`, `test in logic test --filter solver_ --filter prover_ in compiler`; HEAD's drive.nika gives `short checks: full` for packages/logic + tests/compiler/tests/solver_x.nika + docs/briefs/solver/issue-1.md (fails before); `nikaia check scripts/drive.nika` no errors; pre-push green.
Gate: green
Deviation: --handover is not run by a test program (it builds the compiler in the tree worktree); its new checks were checked by `nikaia check` and by reading only.
Found: none
Needs: none
Changelog: Driver: a pinned lane's landing runs only its package's tests and the compiler's solver_/prover_ tests unless it touches crates/, std/ or a Cargo manifest; the watched tests, `nikaia test --std` and the lowered digest move to `--handover`.
Issue: broke I5: To build item 1 names `std/`, a directory this repository does not have (std lives under crates/), and "the lane package's own lowered output, if any" names none for packages/logic
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 70fb0c9d8ba59dccb628c3012b25d31698643eea3006564290d2fd763decbd7c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
