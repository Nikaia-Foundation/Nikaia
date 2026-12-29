Result: done
Tests: `use_refused_path_nk1337` and `a_nested_directory_is_a_package` with `--both-settings` passed; pre-push `expectations` green (1551 tests) and `warnings` green (401 in 335 files, none above the census); `cargo clippy --all-targets -- -D warnings` finished without errors.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the single-file `scripts/warnings.nika` run ran past the 120 s tool timeout and had to be waited for in the background.
Fact: Core | `nikaia run scripts/warnings.nika -- PATH` can run past the 120 s tool timeout even for one file, so start it with `run_in_background` (2026-12-29, 62f98522f2).
