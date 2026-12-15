Result: done
Pushed: local 49058cc4 e4a7c72e a6fa9bb2 42aa9ab2 540ce825 d731dba3 d368b8af 80fcc64f
Body: std gains fs::size and time::utc_text (Nikaia, runtime/paths.nika and runtime/time_spans.nika) and fs::free_space (statvfs), process::id, process::parent_id and process::find_program (the PATH lookup that run uses), the last four Rust platform primitives under ADR-platform-layer-v1 D2/D4, listed for #557 / #125; fs.rs keeps a small Rust adapter that turns tree_size's Thrown into the plain IoError the contract declares; lib.rs allows clippy::needless_borrows_for_generic_args on the runtime module; then one commit per script moves the table's sites (agent, analysis_cost, drive, facts-collect, gate, pre-push, solver) off sh; drive_mb rounds up to whole MB, as du -m does
Tests: new fs_size_and_free_space and process_id_find_program_and_utc_text pass at both settings, and the old binary refused both with NK1171; drive_cleanup, drive_waiter_state, gate_full_dry_run, pre_push_expectations, pre_push_generated, pre_push_staged_only, facts_collect_knowledge, analysis_cost_names_every_analysis, analysis_cost_per_file_names_every_analysis, agent_script and solver_targets all pass; it the_shipped_std_ledger_agrees_with_its_nikaia_sources passes; clippy -p nikaia-std --all-targets is clean; pre-push is green for each commit
Gate: green
Deviation: no depth-limited walk was built: fs::read_dir covers depth 1, fs::walk covers unlimited depth, and no site in the table needs another depth
Deviation: fs::size counts file bytes, not the disk blocks du counts, so drive_cleanup.stdout now says an empty incremental tree holds 0 MB where du said 1 MB
Found: none
Needs: none
Changelog: std: fs::size, fs::free_space, process::id, process::parent_id, process::find_program and time::utc_text; the scripts call these, not sh, for du, df, find, wc, cat, sha256sum, date -u, $PPID and command -v (#3609)
Issue: met I1-I13; the table's line numbers had drifted a few lines, but the sites were easy to find by their commands
Friction: nikaia fmt --check prints the name of every space-indented script and test even where the change is only mine, so I could only use pre-push's fmt, which checks staged files
Disk freed: 0; target/nikaia-project-tests 817M, / 7.3G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
