1. The most time went to waiting on two background rounds: the build and `lower-std` cycle, then clippy with the tests. Pre-push's 1005 expectation tests were the third wait. Most of the reading went on checking whether the emitter, trust and placement code needed a change for sets; none did.
2. I had to look up the commit that built #2114 (5bab28bac), which shows the option is one signature line in `std.contracts`. I also had to find where `NK1146` is decided: `check_core_call_named_call` in `check_core_call.nika`.
3. Checks: the probes, both new tests with `--both-settings` and on `$NIKAIA_OLD`, `room_held_ahead_by_the_constructor`, `std_contracts_hand_entries_agree_with_rust`, `it` `options_only::` and `one_name::`, clippy, `lower-std`, pre-push. Wasted:
   - the first clippy run, because my `head` cut off its result
   - three probes through `probe.nika`, which refuses absolute paths
   - one `--bless` that needed `--bless-stderr`
   - a dry run whose hunks my own `grep` hid
4. In `builder.md`, say that scratchpad probes run with `target/fast/nikaia run FILE`, and that a new refusal test is recorded with `--bless-stderr`.
5. `complete`
   - `knowledge: Core | An option on a std constructor that lowers to with_capacity is declared only in the signature of its ::new entry in std.contracts; emit_call_room in emit_core_args.nika writes the call.`
6. Traps:
   - `Fact: Scripts | scripts/probe.nika --file refuses an absolute path, so a scratchpad probe runs as target/fast/nikaia run FILE.`
   - `Fact: Core | A new test whose program is refused is recorded with nikaia test --filter NAME --bless-stderr; plain --bless fails while no .stderr exists.`
   - `Fact: Core | nikaia test --project tests/compiler can rewrite the toolchain line of the tracked tests/compiler/nikaia.lock to the local rustc; restore that file before committing.`
7. `Fact: none`
