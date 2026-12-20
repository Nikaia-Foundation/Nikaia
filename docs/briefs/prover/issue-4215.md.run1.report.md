Result: blocked
Pushed: none
Tests: no change made; 2026-12-19 5004c9db8, logic cold `check --bounds src/sv_simplex.nika` wall 161.1 s; gdb samples: 21 of 26 under `nikaia::bounds::proven_opened`, every `rules_settle` sample (12) runs `rules_holding_why`->`rules_check_once`->`rules_check`->`bounding_pass`, none in `new_var`
Gate: green
Deviation: none
Found: The `--bounds` report's and NK1316's opened walk (`crates/nikaia/src/bounds.rs` `proven_opened`, called from `bounds_report.rs` `report_checked` 211 and `unproved` 316, run inside `proofs::apart` so it touches no book, ADR-prover-found-facts-v1 D3 as amended 2026-12-17, #4009) cannot read or keep the ADR-369 D4 rule seeds (traced: with no book, `proofs_rules_here` returns empty and `proofs_mark` returns false). So each round starts `rules_holding` for SvSimplex from all 981 candidates (opened digest cc7015b7…, against the book's 99adda67… for the closed walk, which hits with 37 seeds): 16 found-phase plus 14 proven-phase searches in one `check --bounds src/sv_simplex.nika` of packages/logic, about 80 % of its 161 s wall. A fix would seed the opened walk, either from the book under a place of its own (the book changes, against D3's "apart") or from the closed walk's kept rules plus the opened-only candidates (this can find fewer rules and change NK1316 sites). no decision yet
Needs: supervisor decision: may the opened walk of #4009 (ADR-prover-found-facts-v1 D3) read and keep rule seeds in the book under its own phase, or start from the closed walk's kept rules plus the `pub`-field candidates?
Changelog: none
Issue: wrong I7: `ref mut self` copies or clones a vector in `new_var`: the lowered `sv_simplex.rs` 360-377 holds plain `push` calls; wrong I7: a push reallocates without growth: no gdb sample is in `new_var` or in `Vec` growth; wrong I7 (in part): the time measure misattributes: the 48.9 s is `rules_holding`'s search for type SvSimplex, charged to `new_var` because it is SvSimplex's first body in each round after `rules_held_clear`, and it runs in the unseeded opened walk; the solver build is not the cost
Comment: #4041 Fact: Ledger and bounds proofs | 2026-12-19, 5004c9db8: the 48.9 s of returns `rules_settle` in logic cold `check --bounds src/sv_simplex.nika` is the opened walk (`bounds::proven_opened`, run apart from the book by #4009). Its SvSimplex rule searches start unseeded from 981 candidates each round (digest cc7015b7…). The closed walk hits the book's seeds (99adda67…, 37 rules). 21 of 26 gdb samples fall under `proven_opened`.
Friction: the summary of #4041 named `SvSimplex.new_var` as the cost; only gdb stacks with host frames (`report_checked`->`proofs::apart`->`proven_opened`) showed it is the opened second walk, with no book
Disk freed: target/nikaia-project-tests 768M, / 39G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4219
