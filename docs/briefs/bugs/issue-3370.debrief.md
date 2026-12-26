1. **What cost the most:** the build cycles. A change to a `bounds_*.nika` re-proves std, and I needed four runs: a parse error from `ref (i64?, i64?)` cost one, the fixpoint another, and re-citing the ADR in comments shifted byte offsets and forced a third. The `fmt` detour cost about four turns.
2. **What I looked up that the brief could have given me:**
   - ADR-361 is archived; its successor is ADR-prover-loops-v1.
   - A test with a `.bounds` expectation needs an empty `.bounds` file before `--bless`. Otherwise bless writes only `.stdout`, and the first fails-before run passed for nothing.
   - The let handler is `bounding_let` in `bounds_walk.nika`.
3. **Checks:** the probe on old and new binaries, the lower-std fixpoint, 32 neighbour tests, clippy, and pre-push (run twice). Wasted: the first fails-before run (no `.bounds` yet), the neighbour run that raced with my bless, and the first pre-push, which found the archived citation only after a full cycle.
4. **One change that would have saved the most:** builder.md should say "check an ADR number against `docs/history/adr/README.md` before writing it into code", and "a new bounds test starts with `: > NAME.bounds` before `--bless`".
5. **What the issue lacked:**
   - `wrong I3`: the supervisor comment cites ADR-361 D13, which is archived; the live record is ADR-prover-loops-v1 D13.
   - `knowledge: Probes | a bounds test's expectation is NAME.bounds, which bless writes only when the file already exists.`
   - `knowledge: Lowering and lower-std | bounds_walk.nika on HEAD is not in nikaia fmt style (about 686 lines re-indented).`
6. **Traps the next builder will meet:**
   - Fact: Core | `nikaia test --bless` writes a `.bounds` file only if one already exists, so create it empty first or the test checks no proofs.
   - Fact: Core | Cite the live ADR, never an archived number like ADR-361 (pre-push adr-refs goes red); the mapping is in `docs/history/adr/README.md`.
   - Fact: Lowering and lower-std | A parameter typed `ref (A, B)` does not parse ("Expected identifier"), so pass the parts as two parameters.
7. **For the next builder in Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | Facts a `let` records are pushed in `bounding_let` (`bounds_walk.nika`), flags in `bounding_flag_set`/`bounding_flag_holds`, and an `if` condition is read by `bounding_claim`/`bounding_denial`.
   - Fact: Ledger and bounds proofs | Measure with `target/fast/nikaia check --bounds F.nika`; the D13 bool-let fix (b1e95978, 2026-12-14) took the probe from 0 to 2 of 3 indexes proved and moved proofs in 17 other lowered files.
