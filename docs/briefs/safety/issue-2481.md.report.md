Result: done
Pushed: local 02284768 (fs::copy_between copies a file from one root into another and keeps its mode), local 1b22d2fd (The raw-sink check pairs each root of fs::copy_between with its own name)
Body: Step 1 adds the `[fn."fs::copy_between"]` contract, its fs.rs function (two `resolve` calls, one `std::fs::copy`, the error mapped as `copy` maps it), the test `fs_copy_between` and the Part III 17.1 entry. Step 2 is a defect in the same area. On the new primitive, `prover_raw_sink` treated every argument before a root as a name under that root. So `fs::copy_between(asked, fs::scratch(), "f", fs::Root::Anywhere)` drew a false NK1308; an outside `to` under `Anywhere` got the `untrusted-paths-read` key, not write; and a root passed in through a function parameter at `to_root` was never checked. The fix adds `raw_sink_first_name` (each root is paired with the name just before it), puts `copy_between` beside `copy` in `raw_sink_operation`, and lets `raw_sink_root_param` take `from_root` / `to_root`. Added Rust (ADR-platform-layer-v1 D6, for #557 / #125): `fs::copy_between` in crates/nikaia-std/src/fs.rs, 15 lines. The `wasm32` availability table of 17.1 does not list `copy_between`: whether OPFS offers it is not decided.
Tests: fs_copy_between and a_two_root_copy_checks_each_name_under_its_own_root, new and blessed. On the old binary, fs_copy_between was refused with NK1171 (`fs` has no function called `copy_between`). There the prover test gave a false NK1308 on line 18, the read key on line 19 and nothing on line 21. The raw-sink, fs::copy and fs::rename tests plus both new ones: 49 passed, `--both-settings`. lower-std fixpoint clean. `cargo clippy --all-targets -D warnings` clean, `cargo fmt --all` clean, pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `fs::copy_between(from, from_root, to, to_root)` copies a file from one root into another and keeps its permission bits. It is the first platform primitive (ADR-platform-layer-v1 D7 item 1). Its raw-sink check (NK1308) judges each name under its own root.
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 1.6G, / 9.6G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
