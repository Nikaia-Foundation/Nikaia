1. **Most time:** two scratch builds of the yaml bench (about 1.5 min each), callgrind runs, and reading winnow-grammar's generated code and stream codegen. The bytes-copy experiment (a whole package copy plus a build) disproved its hypothesis but cost the most.
2. **Lookups:** the earlier run's scratch projects and `measure.sh`, which I found by searching the scratchpad and should have been in the brief. Also the winnow-grammar checkout path, ADR-grammar-input-v1 D1/D2, the fact that `emit_core_leaves` already picks `OverBytes` for a same-package walk, and that the generated yaml Rust lives in `target/nikaia/gen/yaml/yaml.rs`.
3. **Checks:** callgrind of mem and stream (needed), the inpkg bytes-walk measurement (useful as a ruled-out path), and the tree view of `attempt` (useful). Wasted: the `--tree=caller` view of the edge `Blanks`, whose LTO-folded symbols were meaningless. Also, my report says "Disk freed: about 3 GB", but `du` showed only 82M in the scratchpad. That figure is wrong, not measured.
4. **One change:** a rerun brief should give today's figures, the measurement script and the two programs. I would then have seen in one turn that scalars was already done and that deep's gap is the one tracked parse.
5. What the issue lacked:
   - `wrong I7`: the comment's cause (the prefix re-parsed as the window grows; a fold item avoids it) no longer held after ce68d22.
   - `broke I7`: the issue names no file or function for the remaining cost, which is winnow-grammar's tracked copies (`codegen/stream.rs`).
   - `broke I5`: there is no probe snippet; the bench programs are named only in prose.
   - `knowledge: Measuring | the yaml-bench inputs deep, scalars and large are each a single document, so stream-versus-memory costs on them measure one step's parse, not the fold.`
6. Traps:
   - `Fact: Measuring | Under LTO, callgrind attributes folded identical functions to one symbol (an edge `Blanks` "called" from `Sender::send`), so exclusive costs of small generated parsers are unreliable; compare inclusive costs of whole rules.`
   - `Fact: Lowering and lower-std | A walk of a `@stream` entry over `Bytes` in another package always uses the text grammar (`__nikaia_walk_<G>__<rule>` calls `<G>::`), while one in the same package uses `<G>OverBytes`; over bytes the tracked stream costs more.`
