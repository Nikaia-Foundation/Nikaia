Result: partial
Pushed: local 3c4f0b2e (inventory and rod D15 lines), d621b0a9 (project_drive.nika, 28 NK1308 sites to 11), 06001c01 (project_tests.nika, 35 to 0)
Body: Names are opened under the directory they were read from (D13), and the rustc store key is guarded with path::is_component (D14). fs::copy across two Dir roots became read+write, so mode bits are dropped (spliced sources, test .in inputs). Left: comptime_bundle, project_members, describe, proofs_answers, sysroot_cache, lsp, sources, modules; scripts/ (about 210 sites); packages/yaml tests.
Tests: splice, rustc store and a_published test programs, both settings, 11/11; examples/report output tests 2/2; inventory package tests 2/2; publishable copy checked by hand (stale file removed); lower-std fixpoint; pre-push green
Gate: green
Deviation: step 1's test already exists as a_manifest_allows_untrusted_paths_per_operation_and_source (#2303), so no new test was added. nikaia has no D15 line: there is no nikaia.toml to put it in.
Found: no NK1308 for a Dir root taken from outside: `let dir = cli::args().nth(1) ?? "."; let at = fs::Root::Dir(dir); println(fs::read_to_string("x", at))` gives no warning under nikaia check, but ADR-raw-sinks-1 D11 says such a root is itself a sink; suspected cause in prover_walk.nika prover_raw_sink (root_part outside test)
Found: no NK1308 for an unguarded Root::join: with `key` from fs::read, `fs::read(... , fs::Root::Dir(cache).join(key))` gives no warning, but D14 asks for an is_component guard; suspected cause in prover_walk.nika, Root::join not walked as a path part
Found: where nikaia's own D15 line lives, no decision yet: no nikaia.toml exists, and project_check_raw_sinks_in_std (project_check.nika:333) passes allow=[]. project_drive's paths from Cargo dep-info and the compiler's record (lines 685-728, 1644) and rustc's --out-dir (1664, 1682, 1685) need untrusted-paths-read=["file"] and untrusted-paths-write=["args"]
Found: how single-file scripts/*.nika state D15, no decision yet: a nikaia.toml in scripts/ makes nikaia run scripts/x.nika fail with "not the entry point of the project", and their roots come from cli::args, which no proof covers under D11
Needs: supervisor decision
Changelog: none
Issue: wrong I3: the issue assumes a nikaia.toml for nikaia and manifests for the scripts, and neither can exist; wrong I4: the scripts' site count is about 210, not 52
Friction: every nikaia run scripts/*.nika now prints dozens of NK1308 warnings; lower-std prints none, so each file's sites take a 7-minute nikaia check FILE to list
Disk freed: about 5.9G (this run's rust-library-splice/-user cache entries); target/nikaia-project-tests 510M, / 17G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-11-20: accepted as partial; the two prover defects are filed as #2440 and #2441, the D15 questions for the compiler and the single-file scripts as #2442 and #2443 (proposals with the owner); the rest of #2302 (the compiler files left, scripts/, packages/yaml tests) waits for those and is blocked until then.
