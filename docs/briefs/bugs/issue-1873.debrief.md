1. **Most time:** waiting. One build plus `lower-std` (about 10 minutes) and the `it` filter run (about 4 minutes). I also wasted two turns trying to wait in the foreground before I let the background wake-up do it.
2. **Looked up:** how `std.contracts` writes a by-value method on a Copy type (`(self) -> T`, found in `time::Duration::in_hours`). Also that `std.contracts` is compiled into the binary, so a probe needs a rebuild before it shows the change. I also had to find where game.nika runs the speed variant and what input it takes (fasta). None of this was in the brief.
3. **Checks run:** the issue's probe; the three new tests with `--both-settings`; the fails-before run on `$NIKAIA_OLD`; the old and new speed.nika outputs on fasta 25000; the `it` tests `contracts::`, `touch_sets::` and `keeps::`; `pre-push`. Wasted: the first probe, run before the rebuild. The `it` run was probably unnecessary, since a pure contracts addition changes no lowering, but it was cheap insurance.
4. **One change:** a facts line saying that a `std.contracts` edit needs `cargo build` before a probe sees it, but no `lower-std` fixpoint unless lowered files change. With that, a run can skip the second `lower-std`.
5. **What the issue lacked:**
   - `knowledge: Core | a method on a Copy std type is declared signature = "(self, …) -> T" in std.contracts, as time::Duration::in_hours shows.`
   - `rules-gap: step 5 gives no command for checking that speed.nika's output is unchanged (input generator and size).`
6. **Traps:**
   - `Fact: Core | std.contracts is compiled into target/fast/nikaia, so a new std entry draws NK1171 in probes until cargo build --profile fast -p nikaia has run.`
   - `Fact: Tests and the gate | a benches/game speed.nika is checked against its old version with "nikaia run benches/game/fasta/main.nika -- 25000 > in" as input, then cmp of both outputs.`
7. **Work area (std entries):**
   - `Fact: std entries | a new fn."Type::method" entry in crates/nikaia-std/std.contracts that maps one-to-one to a Rust method needs no emitter change and leaves lowered/ unchanged (2026-12-02, 87fdcb27).`
