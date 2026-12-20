1. **What cost the most:** waiting on test runs. The 682 moved tests took about 40 minutes in one run, and every rerun or bless pass after a fix took 8–10 more. I ran three `lower-std` cycles, about 10 minutes each. A whole-file `nikaia check` of four compiler files ran past 10 minutes before I killed it.
2. **What I looked up:**
   - Where `process::run` was special-cased beyond the raw-sink checks: `text_tiers` `std_option_lists`, the emitter's held receiver in `emit_core_reads`, and `buffers` `struct_made_by`.
   - That `--bless-stderr` creates new `.stderr` files for tests that had none.
   - That `scripts/scratch-root.nika` matches call idioms as text.
3. **Checks:**
   - Useful: the full run of the moved tests; fails-before on `$NIKAIA_OLD`; `nikaia lower` of a probe, which showed the E0716 hold at once; pre-push's expectations step.
   - Wasted: the whole-file `nikaia check` of compiler sources (`lower-std` reports the same refusals faster); one pre-push run whose red `derived` my script ignored, which cost a follow-up ledger commit.
4. **One change:** builder.md could say: "a mass migration first runs only the tests whose expectations or forms differ, grouped by first error; do not run the whole set before the compiler gaps are fixed".
5. **What the issue lacked:**
   - `broke I8`: step 7 does not list `crates/nikaia/tests/it/process.rs` and `prove.rs`, `guide/contracts.md`, the `website/*.html` examples, or `runtime/raw_sinks.nika`'s run-time message.
   - `rules-gap`: Done when's `git grep` also matches comments that name the old call.
   - `knowledge: Self-hosting, std and contracts | process::run had special handling in text_tiers (literal lists to env:), emit_core_reads/buffers (a call's struct held under a field read) and check_arith (NK1286 on options); a method-chain replacement needs each of them extended to std method calls.`
6. **Traps for the next builder:**
   - `Fact: Tests and the gate | --bless-stderr writes a new .stderr for every test it blesses that prints warnings, even where none existed; delete those that were not there before.`
   - `Fact: Core | pre-push's derived step is red when a project's src/*.nika changes (tests/page-examples, tests/compiler/src): run nikaia build in that project and commit its nikaia.derived and nikaia.lock with the source.`
7. **For the next builder in this area:**
   - `Fact: process::command move (#4274) | As of a503404f (2026-12-20) git grep "process::run(\|process::spawn(" -- '*.nika' finds 9 lines: 8 comments in crates/nikaia-compiler/src (one is check_members.nika's NK1314 help) and process_shell.nika's comment; step 7 is the remaining work.`
   - `Fact: process::command move (#4274) | tools/process-command.nika --strings moves the calls inside plain string literals; an f-string, a raw string or a literal holding a line break is left and must be edited by hand.`
   - `Fact: process::command move (#4274) | a_proof_only_the_new_engine_finds_is_kept_as_its_log fails on e06841898's binary too (2026-12-20), so it is not a migration regression.`
