1. **What cost the most:** getting a ledger out of the issue's "package with only `[package] name`" probe. `nikaia check` with no file gave a usage error, `nikaia build` wanted `src/main.nika`, and `probe.nika --file` refused a scratchpad path. In the end, `nikaia lower pb.nika` on one file wrote `nikaia.contracts` beside it at once.
2. **What I looked up:** ADR-text-positions-v3 D5, D8 and D9; that the ledger entry is hand-written in `crates/nikaia-std/std.contracts`; and `check_pos_move` in `check_core_places.nika`, which refuses a move whose text it cannot follow. The supervisor's comment could have named that function.
3. **Checks run:**
   - The NK1214 and NK2305 probes.
   - The cycle (`lower-std`, build, `lower-std`).
   - The new test on the new binary and on `$NIKAIA_OLD`.
   - `--filter text_pos`, the yaml committed-contracts test, and `pre-push` with expectations.
   - `nikaia lower` of `pb_a` on both binaries.

   Wasted: the package `check`/`build` attempts, and the first `--file` probe from the scratchpad. The second `lower-std` was routine, since only the contracts changed.
4. **One change that would save the most:** builder.md or Core should say that a function's ledger claim (`panics`, `sync`) is read by running `nikaia lower F.nika` on a single scratch file, which writes `nikaia.contracts` beside it.
5. **What the issue lacked:**
   - `wrong I7`: the Found's cause (the `scalars:`/`graphemes:` slice can panic until #743) no longer held; D5 and D9 are enforced. The supervisor's comment already suspected this.
   - `broke I5`: the probe named no command that shows the ledger, only "in a package".
   - `knowledge: Core | std's panics claims are hand-written in std.contracts, so a claim fix is a contracts edit, a rebuild, and no lowered change.`
6. **Traps for the next builder:**
   - `Fact: Core | nikaia lower F.nika in the scratchpad writes nikaia.contracts beside F, the quickest way to read a function's panics or sync claim.`
   - `Fact: Probes | scripts/probe.nika --file takes only a path below the working directory; copy a scratch file under target/ first.`
   - `Fact: Probes | a task started with async in a function without throws is NK2605 when the callee's ledger says panics = true, which makes it a one-file test of any panics claim.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | str::before, after and split_at still claim panics = true in std.contracts with a stale "until D5" comment, though D5, D8 and D9 are enforced (checked 2026-12-15 at HEAD 290daeaf1; bf1b7a4b set forward and back to false).`
