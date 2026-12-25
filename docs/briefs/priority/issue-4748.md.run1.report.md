Result: blocked
Files: none
Body: Stopped before the first edit; the owner's decision of 2026-12-23 names `let _ = stats` as "the existing form", but the language refuses that form today, by an ADR and by Part I. All five To build items are unbuilt. Item 3 (NK1431, refuse a `main` parameter starting with `_`) and the check half of item 1 do not need the form; the hint of item 2, the read rule of item 1, the spec bullet and the second test do, and a warning denied under `--deny-warnings` with no accepted way to ignore the option would leave the user stuck, so nothing was built alone.
Pushed: none
Tests: probes only, on target/fast/nikaia, which holds 67bfc958c2. The issue's symptoms (a) and (b) reproduce: `nikaia check` is silent, `run --deny-warnings` prints the warning and `hi`, exit 0, and `fn main(_stats: bool = false)` gives `---stats` in `--help`.
Gate: green
Deviation: none
Found: none
Needs: #5186; supervisor decision, since `let _ = NAME` is refused on purpose (ADR-291 D7; Part I, the paragraph "`_` is not a name; it is the ignore pattern"; the NK1144 row of Part III). Probe: `fn main(stats: bool = false) throws {\n    let _ = stats\n    println("hi")\n}` with `nikaia check` gives `error[NK1144]: `let _ = …` binds nothing, so there's no reason for the `let`.`, exit 1. Choices: (A) amend ADR-291 D7 so that `let _ = NAME` is accepted where NAME is a parameter, and say whether that is `main`'s parameters only, every parameter, or any bound name; every other `let _ = expr` stays NK1144; To build then also amends D7, the Part I paragraph, the NK1144 row and `a_let_that_binds_nothing` in check_buildtime.nika. (B) keep D7 and choose another form; tried today with `run --deny-warnings`: `stats` alone as a statement draws `warning: Path statement with no effect.` (exit 0), `fn main(_: bool = false)` is a parse error (``Expected `)` here, but found `=` ``), and `let (_, _) = (stats, 0)` runs without a warning but is no form to recommend. Builder's reading: A for `main`'s parameters only is the smallest change that gives what the owner asked for, but it reverses part of an ADR, so it was not guessed.
Changelog: none
Issue: wrong I4a: the decision calls `let _ = stats` an existing form with no new syntax, but it is refused today with NK1144 (ADR-291 D7, Part I), and To build names no change to D7, to Part I's paragraph on `_` or to the NK1144 row
Friction: none
Disk freed: none; target/nikaia-project-tests 5.0G, 36G free on /
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
Needs: #5186
