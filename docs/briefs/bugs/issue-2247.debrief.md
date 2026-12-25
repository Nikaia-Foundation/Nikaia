1. **Most turns:** reproducing it. The issue's single-call probe passes on HEAD, so I had to find the shape that doubles (a nested call of the same name). Then I found NK2202 comes from a second walk (`sync::unit_violations`, called from `contracts/sync.rs`), not from the checker's findings. That took a second build cycle.
2. **Looked up:**
   - where findings get their span and how labels pick the word they underline;
   - where NK2202 is produced and rendered (`render_sync_violation`, `project_check.nika`);
   - that `--bless` will not write a `.stderr` (it needs `--bless-stderr`);
   - two ways a `String?` field misbehaves in `??` (moved, or may be missing; `f.help?.clone() ?? ""` works);
   - that `for v in vec` yields views, so pushing one needs `.clone()`.
3. **Checks:** cycle (old `lower-std`, build, new `lower-std`) twice; the fixpoint re-run; the new test and two re-blessed tests under both settings; 13 tests found by a duplicate-finding grep (one, the trait-method test, needed a re-bless); `pre-push`. Wasted: the first cycle, which failed on NK2105 in my own code, and the second cycle, which failed on NK1102. Both were catchable by running the old binary's `lower-std` alone, before building.
4. **One change:** builder.md should say that check findings come from two paths: the `check_walked` findings, and the `sync` walk (NK2202) run from `contracts/sync.rs`. A fix to "every finding" touches both.
5. **What the issue lacked:**
   - `broke I5`: its probe (one `thrice` call) does not show the doubling on HEAD; the failing shape is `words::thrice(words::thrice(x))`.
   - `broke I7`: no cause, not even a suspected one.
   - `knowledge: Core | findings carry their statement's span, and labels underline their word's first occurrence, so repeated sites in one statement render identically.`
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr for a refused program; pass --bless-stderr.`
   - `Fact: Slices | for v in vec yields views; pushing one into a Vec[T] needs v.clone(), or it draws NK1102.`
   - `Fact: Syntax gaps | a String? field read with ?? draws NK2105 (moved) or NK1125; write f.help?.clone() ?? "".`
7. **For the same work area:**
   - `Fact: Diagnostics | NK2202 is built in sync.nika unit_violations, sorted in contracts/sync.rs check, and rendered by diagnostics::render_sync_violation; the other check findings settle in check_walked.nika check_walked_settle (2026-11-22, 083cfe93).`
