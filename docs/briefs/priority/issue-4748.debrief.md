1. Nothing was expensive: about seven tool calls, no build. The largest cost was output: two wide greps for NK codes and `underscore`, printed mostly unread.
2. ADR-291 D7, the Part I paragraph on `_`, the NK1144 row and `check_main.nika` (`main_parameters`, where item 3 belongs). The brief could have handed me all four.
3. I ran probes only: the issue's probe, `let _ = stats`, `_stats`, and three alternatives (`stats` alone, `_: bool`, `let (_, _) = …`). My struct-option probe was wasted: it stopped at NK1273, though Part I 5.5 says such an option is flattened. I didn't follow that up and left it out of the report. I ran no build, test, clippy or pre-push, so `Gate: green` only means nothing was committed.
4. One line in the issue-filing step: run every snippet that the decision or *Done when* says passes, before labelling the issue `ready`.
5. What the issue lacked:
   - `wrong I4a`: it calls `let _ = stats` an existing form, but it is refused with NK1144. I took the rule number from a grep excerpt of `docs/issues.md`, not from the full rule.
   - `broke I4a`: *To build* omits the ADR-291 D7, Part I and NK1144 changes its own second test needs. The rule number is equally unchecked.
   - `knowledge: Core | main's parameter rules (NK1273, NK1274, NK1393) are in crates/nikaia-compiler/src/check_main.nika, called from check_program.nika.`
6. Fact: Probes | `let _ = expr` is refused with NK1144 (ADR-291 D7), so run any `let _ =` form an issue proposes before planning on it.
7. The brief named no topic section, and I measured no figures.
   - Fact: Command line of `main` | "Unused variable" on a `main` parameter shows on `nikaia run` but not on `nikaia check`, and `--deny-warnings` does not deny it (probed 2026-12-25 at 67bfc958c2).
   - Fact: Command line of `main` | `is_rust_internal` in `rustc_words.nika` keeps the "prefix it with an underscore" note on purpose, and `crates/nikaia/tests/it/diagnostics.rs` line 293 lists that note, so check both when changing the hint.
