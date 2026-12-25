1. **Cost:** mostly waiting, about 45 of 65 minutes: the orphaned test and pre-push run of the killed predecessor, then a full second cycle for four redundant `.clone()`s. Working out whose uncommitted diff it was took the first few turns.
2. **Looked up:** the predecessor's state (its transcript, `/tmp/p3583`, step reports). The brief said nothing of a timed-out run or its 31 modified files. ADR-specialization-1 D9 and ADR-403 D4, which settle the cross-package half, I got from its transcript and code.
3. **Checks:** eight test filters (629 passed), two `lower-std` cycles, clippy, fmt, pre-push (1028 expectations), and fails-before. Wasted: the first pre-push, red only on `warnings`, and fails-before on `$NIKAIA_OLD`, which already held the change. I did not rerun the eight filters after dropping the clones; the report says so.
4. **One change:** after a timeout, the driver puts "previous run timed out; its uncommitted files, last step and scratch directory are ..." into the brief. Next best: run `scripts/warnings.nika` before the long cycle.
5. **Issue lacked** (I wrote `Issue: complete` without opening `docs/issues.md` this run, so the rule kinds are my judgement from the prompt):
   - `rules-gap`: *Done when* names only the two-file probe, while *To build* also asks for the call from another package.
   - `rules-gap`: it does not name ADR-specialization-1 D9, which decides that the copy is made in the calling package.
   - `knowledge: Probes | A package offering a typed grammar entry is lowered with every item pub for the program that uses it, and NK1110 stays the checker's.`
6. **Traps:**
   - `Fact: Core | $NIKAIA_OLD can be built from a dirty tree after a timed-out run, so check that it lacks your change (strings BIN | grep NEW_NAME) before trusting a fails-before run.`
   - `Fact: Core | Modified files at the start may be a timed-out run of your own issue: compare the .step reports, drive.log and the previous session's transcript before calling them another agent's.`
   - `Fact: Core | Run scripts/warnings.nika on the changed files before the long cycle, since a redundant clone (NK1350) turns pre-push red at its end.`
7. **Work area:**
   - `Fact: Typed grammar entries | Key files: grammar_types.nika (copies), grammar_packages.nika (library names by path), complete_packages in parser/mod.rs, Parsing in modules.rs.`
   - `Fact: Typed grammar entries | Measure with nikaia test --filter grammar_ in tests/compiler: 148 passed, 2026-12-23, on the tree of 56ed4af9 before four clones were dropped.`
   - `Fact: Typed grammar entries | A cycle's first lower-std took 10 min 9 s and the build 74 s, 2026-12-23, tree of 56ed4af9.`
