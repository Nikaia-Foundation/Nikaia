Result: done
Tests: `a_read_of_a_map_of_untyped` under `--both-settings` passed (1 of 1); `cargo test --test it -p nikaia range_spelling` passed (6 of 6); `scripts/unproved.nika -- --check` exited 0 with all three source trees current; the full suite was not rerun.
Gate: green
Deviation: none
Found: the header of `tests/compiler/tests/a_read_of_a_map_of_untyped_numbers_is_the_number.nika` is stale for a passing test: "// Known defect: A map nothing types, filled by `insert("a", 1)` and read past a jump, ends in NK1343 (#4630)"
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: building the `it` test binary to run the range check took 8 minutes 26 seconds.
Fact: Core | A loop head written `a..b` in any `.nika` file fails `cargo test --test it range_spelling` even where the inclusive end is meant, so write `a..<b+1` or end the line with `// the end included` (2026-12-27, 02f13fc03c).
