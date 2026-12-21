Result: partial
Files: packages/logic/src/sv_sat.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs
Commit: sv_sat: the assignment is read and written through accessors (var_value, is_open, set_value, var_count)
Body: A step towards one byte per literal (#4443 item 2): every reader of `value` in sv_sat.nika outside `lit_value`, `backjump` and the accessors goes through `var_value`, `is_open`, `set_value` and `var_count`, so the representation can change in one place. No change in behaviour.
Part: #4443
Changelog: none
Reviewed: 8be84d2721aec36f18038b8e5c3a5c12ec8cb059e438094e058a107378361551
Pushed: local 3ee70a2e8d85c7eafa232281b959f5eeff9c172b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
