1. Most time: two build cycles (the first took 12m27s), plus an initial `lower-std` of over 2 minutes on a partial edit. The second cycle came from neighbour shapes (dropping lists, list literals, in-place enum parts) that I probed only after the first build.
2. Looked up: ADR-text-representation-v2 D2 (`ref String` stays a held view), ADR-tether-v1 D24, that the keep plan runs before the checker's facts exist, and how `lent_fields` reaches the emitter.
3. Ran: probe matrix on both binaries, `test --known`, 12 `--both-settings` filters, clippy, fixpoint, pre-push, Rust `it` tests. Wasted: the first filter run (killed for the rebuild), one `cargo test` whose grep hid the result line, and a `units::` filter that matched 1 test.
4. builder.md: the probe matrix should name the standard neighbours for a keep defect: in place, list literal, dropping list, `enum` part, `with`, parameter, change while viewed.
5. Issue:
   - `wrong I7`: the suspected function was right, but its check (`ask.viewed`) pointed away from the cause, the undeclared look at the field's type.
   - `broke I7`: only one form was named; the shorthand, `push`, `return`, `enum` part and `with` failed too.
   - `rules-gap`: #4872, the same cause with a known defect in the tree, was not among *Possibly the same*.
6. Traps:
   - Fact: Core | `nikaia test --bless` did not write a missing `.stderr` for a refusal test; create an empty one first.
   - Fact: Core | `scripts/warnings.nika` skips a test program that has a `.stderr` or `.stops` beside it, so a test about a warning records it there.
   - Fact: Probes | Run a Found's plain `String` twin in exactly the quoted shape, since it may fail too with another rustc error.
7. Work area (keeps and buffers):
   - Fact: Keeps and buffers | `buffers.nika` plans keeps before the check, so it reads declared types from `ask.own.types`, never `state.facts`.
   - Fact: Keeps and buffers | A new `Source` kind needs its `plan.calls` key handled in `buffers.nika`, `emit_keeps.nika` and `tether.nika` (`a_value_made_here`).
   - Fact: Keeps and buffers | A cycle after changing `buffers.nika` and five other compiler files took 12m27s (2026-12-25, run of #5180).
