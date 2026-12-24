1. **Cost:** facts keyed by source node only. In an unrolled loop the last turn's answer won for every turn: copy called, caught error, result type. It surfaced as several separate failures, each needing a cycle. The regression 5722759b caused in `??` cost more, as did side probes for 12 `Found:` lines.
2. **Looked up:** how a turn is named in checker and emitter; that a refusal test needs an empty `.stderr` before `--bless`; that a new `nika` block in the specification renumbers two baselines.
3. **Checks:** fixpoint, clippy, fmt, census, pre-push, 11 `tests/compiler` filters, touched `it` modules. Wasted: filter `unroll` (reported no result), the warnings script run over one file after the cycle (the call passed its 10-minute limit; pre-push checks the census too), and one `specification::` run that only showed stale lists.
4. **One change:** for work on unrolled loops, the brief should ask for a probe matrix before the first build: two functions with different result types, different errors, one that can't fail, and a literal argument.
5. **Issue lacked:**
   - `rules-gap`: no list of the per-node facts (`unrolled_calls`, `caught_errors`) that a loop with turns of different types breaks.
   - `rules-gap`: item 3 didn't say what `catch` over `f.call(…)` does when only some listed functions can fail.
   - `knowledge: Lowering | A generic function that walks S::fields can't be called from another package today (NK1343), so a server package over S::functions waits for that fix.`
6. **Traps:**
   - `Fact: Core | A new nika block in docs/specification renumbers tests/specification/EXPECTED.txt and COMPILES.txt: regenerate the first with the specification example, copy the second from the failing test's left side, and diff both without the #N.`
   - `Fact: Core | A test of a refusal needs an empty NAME.stderr beside it before nikaia test --bless fills it; without it the test fails.`
   - `Fact: Lowering | A checker fact about code inside an unrolled loop is keyed by node and turn (turn_calls, turn_errors; check_turn_named, emitter turn_named), never by node alone.`
7. **Next builder (new section, Reflection and unrolled loops):**
   - `Fact: Reflection and unrolled loops | Turns are made in check_program.nika and check_core_pilot.nika, f.call is checked in check_core_method.nika (check_core_method_a_listed_call) and written in emit_core_calls.nika (emit_core_a_listed_call).`
   - `Fact: Reflection and unrolled loops | Touched tests: nikaia test --both-settings --project tests/compiler --filter listed (5 passed, 2026-12-24, working tree of 51c9bb4ab9), then fields (27) and catch (77).`
