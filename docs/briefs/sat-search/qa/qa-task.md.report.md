Result: done
Files: none
Commit: none
Body: The red `cargo build` of c06eda3b does not reproduce: main checkout and target/check-tree (HEAD c06eda3b, clean) both build; check-tree's nikaia-compiler was rebuilt and nikaia linked at 2026-12-25 18:34-18:42, after the 16:38 red. No source change.
Fixes: none
Pushed: none
Tests: cargo build --profile fast -p nikaia green in the main checkout and in target/check-tree (both no-op over existing fresh artefacts); no other check run, no file changed
Gate: green
Deviation: the steps the check never reached after the failed build (--check-short) were not run here; the driver's next check runs them
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the 16:38 check built new crates/nikaia sources against an older nikaia_compiler rlib in target/check-tree (check.log: 58 errors such as no `parser_compare` in nikaia_compiler, all present in c06eda3b's lowered files; it failed after under a minute); why cargo took the library for fresh is unknown. If it recurs, remove target/check-tree/target/fast before the next check, or have drive_check_suite retry a red build once from a cleaned nikaia-compiler. The QA run started hours after the red, with check-tree already rebuilt.
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
