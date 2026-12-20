Result: blocked
Body: nothing built. The issue adds one sink (the `program` of `process::run`) to the NK1308 check, but that check is not built for any sink. NK1308 appears only as a comment in project_settings.nika. #1253 has built steps 1-3 (predicates, process::shell, [allow]/[build] raw-sinks) but not the D2-D6 walk that refuses. #2216 (named under the issue's Needs) is not closed either (only a `Part of #2216` commit), though its literal-name part already makes the EDITOR line pass.
Pushed: none
Tests: probe on target/fast/nikaia built from HEAD c3fd37375: `use std::io\nuse std::env\nuse std::process\nfn main() throws {\n  let name = io::read_line() ?? ""\n  process::run(name, [])\n  let editor = env::var("EDITOR") ?? "vi"\n  process::run(editor, ["file.txt"])\n}` gives `Checked target/probe/main.nika` exit 0; the existing sinks are not refused either: `let name = io::read_line() ?? ""; let t = fs::read_to_string(name, fs::Root::Anywhere)` exit 0, `html::Raw(name)` exit 0
Gate: green
Deviation: none
Found: no raw sink refuses data from outside the program today (ADR-raw-sinks-1 D3, Part III 13.3 say NK1308): `use std::io\nuse std::fs\nfn main() throws {\n  let name = io::read_line() ?? ""\n  let t = fs::read_to_string(name, fs::Root::Anywhere)\n  println(t)\n}` gives `Checked` exit 0, and `html::Raw(name)` and `process::run(name, [])` give the same; NK1308 is emitted nowhere in crates/ (traced: grep finds it only in a comment in project_settings.nika); this is the part of #1253 still to build after raw sinks steps 1-3
Needs: none (supervisor, 2026-11-20: the NK1308 check is on develop since issue 2303, issue 2216 is closed, issues 1253 and 2242 are umbrellas)
Changelog: none
Issue: broke I4: it does not name its real dependency, the NK1308 check of ADR-raw-sinks-1 D2-D6 (#1253, steps 1-3 built, no refusal yet). Without that check its To build item 1 cannot refuse anything; broke I5: its probe has no `use std::io`/`std::env`/`std::process` lines and no `fn main() throws`, so as written it draws four NK1117 errors and not the result it describes
Owner: none
Comment: #1253 The NK1308 refusal (ADR-raw-sinks-1 D2-D6) is not built for any sink yet: `fs::read_to_string(io::read_line() ?? "", fs::Root::Anywhere)`, `html::Raw(..)` and `process::run(..)` all check clean on HEAD c3fd37375. #2217 (process::run's program, D10) waits for it.
Friction: none
Disk freed: none; target/nikaia-project-tests 349M, / 20G free of 252G, no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: none (supervisor, 2026-11-20: the NK1308 check is on develop since issue 2303, issue 2216 is closed, issues 1253 and 2242 are umbrellas)
