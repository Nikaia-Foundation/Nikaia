1. **Most turns:** the signed-count loop, `for k in 0..<a` with `a: i64`. Several 5–10 minute debug builds went into finding why the list's pre-loop length facts were lost:
   - the loop change dropped them;
   - the fresh name `xs.len()#N` sat under the list's name, so the element check rejected it.

   The struct form then needed one more debug build. It turned out a struct literal field given a name stated nothing about its length.
2. **Looked up:**
   - how found returns are measured (`BoundsReturns`, the measuring walk, guards);
   - `bounding_built` / `bounding_for` in bounds_walk.nika;
   - `TermArena.mentions` (an exact name match);
   - the `.bounds` file format;
   - that `eprintln` inside the compiler needs `catch {}`.

   A pointer to `bounding_return_lengths` and to `bounding_measured` (the call side) would have saved several reads.
3. **Checks:**
   - Useful:
     - probes per shape (st.nika, c.nika);
     - the debug prints of the return's facts, which found both causes;
     - comparing every `.bounds` against `check --bounds`;
     - the unfixed-binary run;
     - the 4 touched tests at both settings;
     - fmt, clippy and pre-push.
   - Wasted:
     - one build lost to `eprintln` without `catch`;
     - one build of the wrong `others` hypothesis (I wrongly assumed `mentions` matches by prefix).
4. **Change that would have saved the most:** builder-facts should say how to trace a prover walk's facts at a return (the facts held there, through `walk.arena.text`). `--bounds-trace LINE` shows only the facts at the caller's read.
5. **What the issue lacked:**
   - `wrong I7`: it says the read is proved without the loop; on 840fd710e `return [0, 1]` also drew a checked `s[0]` at the caller.
   - `broke I7`: it named no suspected function (`bounding_return_lengths`, `bounding_built`).
6. **Traps:**
   - Fact: Ledger and bounds proofs | A fresh prover name made of a list's length plus a suffix (`xs.len()#N`) is treated as one of that list's places, so the loop's element check drops facts stated in it; name it apart (`#reachedN`).
   - Fact: Core | `eprintln` in a compiler `.nika` draws NK2605 at `lower-std` unless written `eprintln(...) catch {}`.
   - Fact: Ledger and bounds proofs | `--bounds-trace LINE` shows only the facts at the read on LINE, never a callee's return walk; debug those with prints in `bounding_return_lengths`.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Found returns: `bounding_returns_round` (measuring and plain walk), `bounding_return_lengths` (callee side), `bounding_measured` (call side) in bounds_walk.nika; a struct literal field's length comes from `bounding_built`.
   - Fact: Ledger and bounds proofs | Compare all expectations quickly: run `check --bounds` on each `tests/compiler/tests/*.nika` that has a `.bounds`, from `tests/compiler`, and diff it with the suffix ` - written without their check: …` stripped (195 files, a few minutes, 2026-12-01, commit 69e21888d).
