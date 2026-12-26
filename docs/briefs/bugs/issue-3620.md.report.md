Result: done
Files: tests/compiler/tests/a_key_from_enumerate_looks_up_a_map.nika tests/compiler/tests/a_key_from_enumerate_looks_up_a_map.stdout
Commit: tests: a key bound by enumerate() over a list of String looks up a HashMap[String, _]
Body: The probe already prints `0 a 2` / `1 b 2` at HEAD 10cfffb21 and on the saved binaries d15624003 and 989bbc694; the lowering now writes `get(&m, as_text(&key))` for the enumerate binding. Fixed by an earlier commit (between 4ad6aa9bf and d15624003), so this commit adds only the regression test the issue asks for.
Fixes: #3620
Tests: new a_key_from_enumerate_looks_up_a_map passes with --both-settings; it could not be shown failing, since no saved binary predates the fix
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I5: the probe lacks `use std::collections` and `fn main() throws`, and does not compile as written; with them it already passes at HEAD
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 560M, disk 45G free)
Reviewed: 102b73c61b33948f0e63c3cdc0a13c1e65025ab989f0886e278627f96c229c35
Pushed: local f7c1034060a385fcc490a10a476e0cf37be29cca
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
