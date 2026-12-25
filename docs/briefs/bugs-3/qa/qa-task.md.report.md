Result: done
Files: crates/nikaia-compiler/src/view_changes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/view_changes.rs
Commit: view_changes: the captured view's index is guarded, and the unproved ratchet holds
Body: The short checks were red on `scripts/unproved.nika -- --check`: f2c1771402 (the fix for #4925) added `views[vc_last_named(views, read)]`, the 14th unproved index of view_changes.nika against a ledger of 13. The index is now guarded; a name not found falls to the NK2305 refusal.
Pushed: local c896d95a583d5e5ae131538d76e1613e592d1aa7
Tests: unproved --check green (compiler/src index 972); `tests/compiler` --filter view at both settings 470 passed; clippy, fmt, pre-push (expectations 1142) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (nikaia-project-tests 2.4G, 24G free)
Reviewed: a1669c78fba8e54a6ef57ad219ad2704010239d8fb0281a4a5185787b193834a
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
