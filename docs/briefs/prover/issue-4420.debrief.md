1. **Most turns:** finding out that the D3 widening the issue counts on (a counter growing by the rule's range, #3500) was never built. I traced `FbWalk::write` and `fb_literal_amount`, then searched the log. Next came a kept walk from the user cache that hid my new report line, and a standalone `nikaia check` of the compiler `.nika` that ran past 10 minutes and had to be killed.
2. **Looked up:**
   - how the kept-walk key is built: only the major of `WALK_VERSION`, in `bounds.rs` `walk_key_asked`;
   - the `walk_text` / `walk_of_text` format;
   - where `check --bounds` text is written (`bounds_report.nika`);
   - how a fold is lowered inside `grammar!` (winnow-grammar `codegen_expr.nika` `fold_parser`);
   - `bp_rule_ranges` in `bounds_proven.nika`.
3. **Checks:** two cycles (`lower-std` / build / `lower-std`); bless, `--both-settings` and a `$NIKAIA_OLD` run of the new test; `it fold_counters::`; `--lib bounds`; clippy; `warnings.nika`; pre-push.
   - **Wasted:** the standalone `nikaia check` of the compiler files, the first `check --bounds` run without `NIKAIA_FRESH_WALKS`, and `--lib bounds`, which ran 0 tests.
4. **One change:** builder.md should say that `check --bounds` after a prover change can show a stale kept walk; use `NIKAIA_FRESH_WALKS=1` once, and the run also rewrites the walk.
5. **The issue:**
   - `wrong I7`: it treats D3's widening by the folded rule's range as built; only the ADR text landed (f73885f68).
   - `broke I5`: no probe shows 1BRC's `sum` with a bound today. One `check --bounds examples/1brc.nika` run would have shown "a parameter whose callers do not prove a bound".
   - `rules-gap`: item 2 (versioned lowering inside `grammar!`) is a block on its own; the issue names no files for it, such as the entry call site `parse_bytes_pieces` or the `proven_arithmetic` keying.
6. Fact: Ledger and bounds proofs | A kept walk is keyed by `WALK_VERSION`'s major only, so after a y raise or a fresh prover change `check --bounds` can print the old walk; run once with `NIKAIA_FRESH_WALKS=1`, which also rewrites the kept walk.
   Fact: Core | `nikaia check` of a single compiler `.nika` can run over 10 minutes; use the `lower-std` cycle to check compiler files instead.
7. Fact: Ledger and bounds proofs | Fold counters: `crates/nikaia-compiler/src/fold_bound.nika` (`fb_fold_counters`, `fb_length_below`, `FbProved`), adapter `crates/nikaia/src/fold_bound.rs`, report text in `bounds_report.nika` (`bounds_report_below`), kept walk `b` lines in `bounds.rs`.
   Fact: Ledger and bounds proofs | For k=999, k0=0, w=5 into i64, D4's L is 46163023207481365 bytes (2026-12-21, commit 3c56e97b, test `a_fold_counter_that_fits_only_below_a_length_is_proved_below_it`).
   Fact: Ledger and bounds proofs | `FbWalk::write` takes only literal amounts (`fb_literal_amount`); a counter that grows by a rule's result gets no k until `bp_rule_ranges` is fed to `fold_bound` (2026-12-21, 3c56e97b).
