1. **Cost:** three full build and `lower-std` cycles, each around 10 minutes or more. One was avoidable: `labels[1] = ...`, already in the parked patch, was an unproved index that I only found after the build. A guarded catch-all `match` arm of mine also wasted a short cycle.
2. **Looked up:** Part I 5.4 and 6.6, what `moving_lambdas` and `copied_apart` mean, the README of `known/`, and which open known defects cover moves under a view (#4942, #4866).
3. **Checks:** warnings, fmt, clippy, four test filters, `unproved`, pre-push with expectations, and a 5114-file sweep for false `NK2305`. Clippy, the filters, `unproved` and pre-push ran twice because of the index. The sweep found nothing and ran before the last edit, which only moved the choice of a label. I cut the test output with `tail -4`, so I lost the name of a test that failed once (rustc's warning on `Hiccup`).
4. **One change:** have `builder.md` say that a parked patch gets a grep for new indexes before the first build, and that `unproved` runs right after the first cycle, before clippy and the tests.
5. **Issue lacked:** `complete`; it gave the cause as unknown, which I7 allows.
   - `knowledge: Lowering and lower-std | A lazy step's lambda is written `move` when it is in `facts.moving_lambdas`, which `a_lambda_a_step_moves` in `check_lambdas.nika` decides.`
6. **Traps:**
   - `Fact: Core | A `match` arm takes no guarded `_ if ...`: the catch-all is written `else`, so put an `if` inside the arm.`
   - `Fact: Core | Save a test run's whole output to a file and filter that, since a failure that passes on the next run cannot be named from a `tail`.`
   - `Fact: Probes | Bind the list to a name first in a probe of a kept lazy step: `let r = [0, 1].iter()` used later is NK1343 for its own reason, a dropped temporary (2026-12-27, f9e52fd7).`
7. **Same area:**
   - `Fact: Views and lambdas | `view_changes.nika` refuses changes under a view: `vc_let` binds views, `vc_captures_of` adds what a kept lambda reads, `vc_refuse_by` writes the refusal (f9e52fd7, 2026-12-27).`
   - `Fact: Views and lambdas | `vc_let` cannot tell a move from a copy of a number, a `ref` parameter or a `Shared` handle, so a refusal of `let u = held` under a kept lambda needs a fact from the checker.`
   - `Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check` gave index 844, overflow 887, division 3 for `crates/nikaia-compiler/src` (2026-12-27, f9e52fd7).`
