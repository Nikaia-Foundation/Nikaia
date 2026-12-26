1. **What cost the most:** measuring by hand. I had to patch timing code into a lowered `.rs` file, rebuild, and run several 2.5-minute timing runs on logic. Two of those runs were wasted: the old instrumented binary read `NIKAIA_W41` while the new one read `W41`, and `/usr/bin/time` is not installed. A `cat > edit.py` with no input also sat on stdin in the background for a few minutes.
2. **Looked up:**
   - how `bounding_returns_round` caches a walk (`ReturnsWalked`), the pattern I copied;
   - that `walk.assumed_read` records only the field keys a walk reads, and that `RulesChecked` already compares `fields`/`absent`;
   - that the `NIKAIA_WORK_LOG` walk count leaves out the pre-walks, so it cannot show this change;
   - that `.bounds` test files hold the `check --bounds` output;
   - that the issue's probe is `check --bounds src/sv_simplex.nika`, which needs the file argument.
3. **Checks:**
   - Ran: the `lower-std` cycle and its fixpoint; logic `check --bounds` and `lower-std --bounds`, old against new, both identical; `test --filter field` and `--filter found`; the new test with `--both-settings`; clippy; `ledgers --check` (I saw only its tail); pre-push.
   - Wasted: two timing runs, and an early logic run without the file argument. My new test passes on the old compiler as well, because the change only saves time; I said so in `Tests:`.
4. **Change that would save the most:** a checked-in `--bounds-time` switch, or `NIKAIA_WORK_LOG` lines per phase (fields and returns, found and opened-found, walk against `rules_settle`). Then measuring is one run, with no patching of lowered files.
5. **What the issue lacked:**
   - `wrong I5`: it says the opened walk now costs about 5 s; on adf235fe0 it costs about 78 s, almost all `rules_settle`.
   - `broke I8`: no command for the timing table it asks for by category ("as run 9 did").
   - `rules-gap`: the issue gives no test that fails before a change that only saves time.
   - `knowledge: Ledger and bounds proofs | bp_pre_walks walks are not counted in NIKAIA_WORK_LOG, so a pre-walk saving shows only in timing.`
6. **Traps for the next builder:**
   - `Fact: Core | /usr/bin/time is missing; use bash time with TIMEFORMAT.`
   - `Fact: Core | Never start a heredoc command with a bare cat > file; it hangs on stdin.`
   - `Fact: Ledger and bounds proofs | tests a_types_found_rules_are_kept_in_the_book fails on adf235fe0 (missing opened-found rows), before #4041.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | measure: in packages/logic, NIKAIA_NO_CACHE=1 XDG_CACHE_HOME=<empty> nikaia check --bounds src/sv_simplex.nika, about 135-141 s wall (2026-12-20, 6116acf8).`
   - `Fact: Ledger and bounds proofs | logic closed fields 7.8 -> 4.6 s, closed walks 19.6 -> 16.4 s (2026-12-20, adf235fe0 -> 6116acf8).`
   - `Fact: Ledger and bounds proofs | logic opened phase about 78 s: rules_settle 42.6 s in bounds_returns, 29.6 s in bounds_fields (2026-12-20, adf235fe0); the next gain is a rules_settle carry.`
