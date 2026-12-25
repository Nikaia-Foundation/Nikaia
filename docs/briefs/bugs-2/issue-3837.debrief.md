1. Most time went into four `lower-std`/build cycles of about 8 to 20 minutes each, plus three pre-push runs. Two of the cycles were avoidable: I changed `text::Decode`'s contract to `ref String`, which the contracts test and then the warnings census (NK1261) refused, before I fixed `lends.nika`.
2. I had to look up that `whole` was specified but missing from `std`, that `world.own.functions.contains_key` decides how code arguments are lowered, and which two tests compare `std.contracts` with its sources.
3. Ran: the probe matrix, the touched programs, `packages/json` and `packages/yaml`, `it` (specification, ledger, contracts), clippy, pre-push, and the fixpoint. Wasted: clippy and pre-push on the `ref String` version, and the first `lower-std` with `$NIKAIA_OLD`, which cannot know new `std.contracts` entries.
4. For a change to `std.contracts`, the brief should say to run `it contracts::` and `std_contracts_hand_entries_agree_with_rust` right after the first build, before any other check.
5. What the issue lacked:
   - `broke I5`: the probe calls `whole`, which `std` did not have, and the issue does not say it must be added first.
   - `wrong I7`: the suspected `emit_core_args.nika` only reads facts; the cause is in `check_core_call_on.nika`, with a second one in `emit_core_flow.nika`.
   - `broke I7`: `text::Decode::pieces` failed the same way on unchanged `develop` and would have given a probe that runs.
6. Traps:
   - Fact: Lowering and lower-std | A `std.contracts` entry for a function written in Nikaia that takes code needs `in_nikaia = true`, or its callers lower the lambda without `&mut` and `Result` (NK1343).
   - Fact: Lowering and lower-std | After adding a `std.contracts` entry that a runtime `.nika` calls, build first and lower with that new binary, since `$NIKAIA_OLD` refuses the call with NK1171.
   - Fact: Core | `ref String` on a parameter is NK1261 and turns the warnings census red, so never write it to make a literal lent; look at `lends_in` in `lends.nika`.
7. For the same work area:
   - Fact: Std contracts | `contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources` checks `src/*.nika` modules and `std_contracts_hand_entries_agree_with_rust` checks hand entries, including those of `src/runtime/*.nika`.
   - Fact: Ledger and bounds proofs | `packages/yaml`'s `bounds` test is already red at 5f834fba5a (2026-12-23): 109 operations, 84 proved, where 107 and 83 are expected.
