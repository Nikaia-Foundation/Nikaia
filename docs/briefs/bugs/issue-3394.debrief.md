1. **What cost the most:** finding where the keep for a made-in-call argument is planned (in `buffers.nika`, `made_arguments` → `decide_source`) and where it is written out (`emit_core_args.nika`, `keep_prelude`). It took most of the first context window. Two avoidable build cycles came after that: NK1105 on `let mut x = ""` later given owned text, and a first slot design keyed per call, which broke on two calls of one callee in one statement (#678).
2. **What I looked up that the brief could have handed me:**
   - `tether::Keep::put` needs `'static`, so a struct with a lifetime can never go into a keep.
   - The emitter's `self.borrowing` and buffers' `ask.context.borrowing` differ: a struct with an `EitherText` field gets a lifetime in the emitter only.
   - `contract.mixed` holds `"<result>"` for an `EitherText` result.
3. **Checks:**
   - Run, and useful: the probes on HEAD (which turned up the two Found shapes), three build cycles, the new tests with `--both-settings`, the same tests on `$NIKAIA_OLD`, the related filters (36 passed), pre-push and the commit dry-run.
   - Wasted: the first test run, which failed only on the shared-key case. Putting that case in the probe matrix up front would have caught it before the build.
4. **One change that would have saved the most:** the issue's *Locations* should name `made_arguments` (`buffers.nika`), the keep branch in `emit_core_args.nika`, and `keep_prelude` / `argument_keep` (`emit_keeps.nika`) with line ranges.
5. **What the issue lacked:**
   - `broke I7`: no cause was marked; it did not say whether `made_arguments`' early return for a non-view result (probe 2) was traced or suspected.
   - `knowledge: Lowering | tether::Keep::put requires 'static, so a struct lowered with a lifetime can't be kept and needs a caller slot instead.`
   - `knowledge: Lowering | a struct gets <'a> in the emitter (self.borrowing) also through an EitherText field, which buffers' context.borrowing does not include.`
6. **Traps for the next builder:**
   - `Fact: Core | scripts/probe.nika -- --file takes only a path below the working directory, so copy scratchpad probes under target/ first.`
   - `Fact: Lowering | a local first bound to a literal "" cannot later take owned text (NK1105); start it with String() and use push_str.`
   - `Fact: Lowering | a Rust local whose name starts with _ (like __keep_N) draws no unused-variable warning, so declaring a keep nobody uses is harmless.`
   - `Fact: Lowering | plan keys (statement, "callee#i") are shared by two calls in one statement (#678); per-argument state should be keyed by the argument's node id.`
7. `Fact: none`. No topic section was named.
