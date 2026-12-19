1. **Most cost:** one wasted build cycle. I built the `holds`/`opened`/`handed` fix the issue named, rebuilt, and the probe still failed. Only after that did I find the real gap in `task::crossed`, which dropped the sum before those functions ever saw it.
2. **Looked up:** where the sums are generated (`emit_sums.nika`) and where `main` registers them (`emit_entry.nika`, `fatal_registrations`). Also how `Handed` gets its error: `supervision.rs` `ended` → `task::crossed`, which keeps only types registered with `Cross`. The brief could have named all three.
3. **Checks run:** the probe; the new test on both settings and once on the before binary; the `it` filters for process_exit, supervisor, join and detached; `tests/compiler` filters `supervis`, `fatal` and `join`; clippy, fmt, pre-push, and the `lower-std` fixpoint. Wasted: the `nikaia-std --lib` unit-test run (`error::`/`task::`/`supervision::`), since those modules have no unit tests.
4. **One change:** builder.md could say: "before the first build, trace where the probe's value is lost with a debug-print in the lowered `.rs`." Reading the lowered `main` alone did not show it.
5. **Issue:**
   - `broke I7`: the cause was not marked `suspected`, and it was incomplete. The error was lost earlier, in `task::crossed`.
   - `wrong I7`: the issue said the program ends with `Error: supervisor_Handed(doom…`. On `develop` it ended with `Error: doom`.
   - `knowledge: Core | A supervisor's Handed keeps the child's error only if its type is registered via task::crossing (Cross::<T>), else itself is None`.
6. Traps for the next builder:
   - `Fact: Core | An error type the generated main registers (fatal, crossing, error::sum) must be registered for both the member and the sum, or a box carrying the sum loses it at a thread or supervisor crossing.`
   - `Fact: Lowering | A change to emit_sums.nika adds code to std's own sums (lsp, project_*.rs), so the second lower-std changes lowered files and needs one more build for the fixpoint.`
