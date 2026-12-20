Result: done
Files: crates/nikaia-compiler/src/check_doors.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/manifest.nika crates/nikaia-compiler/src/project_check.nika crates/nikaia-compiler/src/project_settings.nika crates/nikaia-compiler/src/trust.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_doors.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/manifest.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/lowered/trust.rs crates/nikaia/src/project.rs tests/compiler/tests/a_library_pointer_code_builds_only_where_the_application_admits_it.nika tests/compiler/tests/a_library_pointer_code_builds_only_where_the_application_admits_it.stdout
Commit: A dependency's pointer code builds only where the application admits it (NK1309, ADR-pointers-v1 D10), and --trust lists each pointer operation
Body: The checker keeps each raw-pointer operation in CheckFacts.pointer_operations (check_doors a_pointer_operation_outside_unsafe, the one place every D2 operation passes). ProjectCheckHost gets pointer_operations(), which the Rust host only hands through (CheckFacts::pointer_operations_found), as the supervisor decided on #3851. project_check_check decides in Nikaia (project_check_pointers_admitted): a dependency's first pointer operation is NK1309 unless `[allow.packages.NAME] unsafe-pointers = true` or `--allow=NAME:unsafe-pointers` admits it. The key is refused in the application's own `[allow]` and in `--allow` without a package name, since own code needs no key (Part III 13.x text already says so). `--trust` adds `pointer operations (...): N` with path:line:column of each per unit; render_allowed no longer lists `NAME:unsafe-pointers` as a raw sink. Rust added (for #557 / #125): the 8-line host hand-through and the --trust call in project.rs, no decision in them (ADR-platform-layer-v1).
Fixes: #3851
Tests: new a_library_pointer_code_builds_only_where_the_application_admits_it (--both-settings green; FAILED on $NIKAIA_OLD, the unfixed compiler); --both-settings filters trust, raw_sink, untrusted, a_map_, escapes, env_vars, process_run, optional_map_field, cargo_publish, pointer, unsafe, raw_ all green; cargo test -p nikaia --lib project:: green; clippy clean; lower-std fixpoint (second lower-std wrote nothing the build lacked).
Gate: green
Deviation: `--trust` counts pointer operations per file (one unit each), not summed per package; a package of several files shows one count per file.
Found: none
Needs: none
Changelog: A dependency's raw-pointer code builds into a program only where the program admits it with `unsafe-pointers = true` under `[allow.packages.NAME]` or `--allow=NAME:unsafe-pointers`, else NK1309 at its first pointer operation; `--trust` lists every pointer operation with its place and their number (ADR-pointers-v1 D10).
Issue: complete
Comment: #2575 Item 10 (D10, NK1309 unsafe-pointers and the --trust listing) is built under #3851 through the host method pointer_operations. Left of #2575: item 8 (ledger) and item 11 (Miri in CI) as before.
Friction: nikaia fmt reindents multi-line `if` conditions in files it says are formatted (project_check, manifest, project_settings, trust, check_facts: `&& ...` continuation blocks), so each fmt run needs its unrelated reindent hunks reverted by hand.
Disk freed: none (cache 1.1G, / 7.9G free, no new entry over 100 MB)
Reviewed: eba9f2de11ff7b43cd0e48f6af815cbde90d6c6c0481501075a4633679f39317
Pushed: local 557579d93e52e13e6a811172c8369ccf6c973e27
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
