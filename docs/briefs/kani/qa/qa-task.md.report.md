Result: done
Files: tools/kani.nika tools/kani.allow.toml tests/compiler/tests/kani_driver_takes_an_absolute_project.nika
Commit: tools/kani.nika lists the project's tests with `ls` run in it, no stranger-chosen root; drop the inert kani.allow.toml; no needless clone in the test
Body: warnings.nika found NK1308 at fs::read_dir(Root::Dir(project.clone())) and NK1350 at a clone in the test. tools/kani.allow.toml (ADR-raw-sinks-1 D20) is read by nothing in the compiler yet, so it admitted nothing.
Pushed: local 582d374f129298428bcb195f45d6360dbb22827c
Tests: kani_driver_* 2 passed; warnings.nika green on both files
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Comment: #4416 the .allow.toml of ADR-raw-sinks-1 D20 is not read by the compiler (grep finds no reader); tools/kani.nika now lists tests with `ls` in the project instead.
Friction: none
Disk freed: none
Reviewed: c981b740e16b0050156c8ef71cc4238f0f538c34bd729d18f4cd44c49a362e18
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
