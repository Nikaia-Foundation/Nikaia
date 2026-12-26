# Ledger reads of the check's walk, sorted for lowering in phases

The inventory for #3479, for the plan in #761 to split the check into
phase A (typing: calls, methods, the types of locals and expressions),
phase B (the ledger's inference) and phase C (the rules and the emitter).
Measured on `develop` at d553bc04d, 2026-12-08. Nothing in the compiler
changed.

## Method

Every read of a ledger column (`program.contracts`, `std_ledger()`, a
`FunctionContract` or `TypeContract` field, the ledger-level `code_throws`
and `code_locks`) in `check::walked` (`crates/nikaia/src/check/mod.rs`) and
its callees: the `check_*.nika`, the other compiler `.nika` it calls
(`lends`, `panics`, `order`, `view_changes`, `build_eval`) and the Rust
around it (`check/host.rs`, `check/mod.rs`). Found by grep over every column
name, each hit read in its function; hits on the syntax tree
(`item.attributes`, `gram.rules`, `read.places`) left out.

Kinds:

* **A**: a typing read (resolving a call or method, the type of a local or
  an expression) of a column the item loop declares, or of a library column.
* **A-blocking**: a typing read of a column phase B infers for the own
  package.
* **C**: read only by a rule (an NK refusal or warning) or by the emitter.

## Where the columns come from

`ledger_infer_package` (`ledger_items.nika`) runs, in this order: the item
loop (`declare_items`, `declared_function` in `declared.nika`), walk 1
(`host.check_units`, `check_for_the_ledger`, against the own ledger with
only declared columns), then derives, sync, requires, panics, throws,
touches, the keeps fixpoint, sharing, maps, locks, tether, result sources
and defaults. The final check (`check_against_in`, `computes = true`) runs
on the finished ledger. A third walk (`contracts/panics.rs`) runs
`check_for_the_ledger` again for files lowered with their tests.

* **Declared by the item loop**: public, signature, the written sync claim
  (Asserted, From, No), `fails_with = ["?"]` when `throws` is written,
  mutates, mixed, twin_of, interns, pieces, traits, implementations; types:
  public, fields, variants, tethered, mixed, rules.
* **Spelled only in ledger files** (never inferred for the own package):
  ends_by_length, iterates_fallibly, throws_from, step_throws, resumes,
  consumers, threads, streams.
* **Inferred for the own package**: sync_claim (Inferred), fails_with (the
  set), code_throws, panics, places, touches, touches_known, keeps,
  by_value, stores, returns, borrows (result sources replace the declared
  one), at_once, touches_a_lock, code_locks, requires, provenance; types:
  compares, equates, hashes, copies (derives, after walk 1).

The library's columns (std, dependencies) are final before the own package
is checked. So only a typing read of an **own inferred** column blocks
phase A.

## The table

| file:function | column | kind |
| :--- | :--- | :--- |
| check_core_flow.nika:check_core_flow_caught_type | fails_with (via `guarded.thrown`) | A-blocking |
| check_notes.nika:the_one_error | fails_with | A-blocking |
| check_kinds.nika:several_arrive | fails_with | A-blocking |
| check_may_fail.nika:may_fail_here | fails_with | A-blocking |
| check_core_pilot.nika:check_core_grammar_call | fails_with | A-blocking |
| check_core_call.nika:check_core_call_from_given | fails_with | A-blocking |
| check_core_call.nika:check_core_call_set_into | fails_with, code_throws | A-blocking |
| check_core_call.nika:check_core_call_kept | code_throws | A-blocking |
| check_core_call.nika:check_core_call_unresolved | fails_with, code_throws | A-blocking |
| check_core_args.nika:check_core_a_called_field | code_throws | A-blocking |
| check_core_args.nika:check_core_a_called_field | code_locks | C |
| check_core_call.nika:check_core_call_on | places (panics.nika:places_of_task) | A-blocking |
| check_core_expr.nika:check_core_expr | panics, places (panics.nika) | A-blocking |
| check_core_stmt.nika:check_core_stmt_declared_walk | fails_with (`Ty::Seq.fails`) | A-blocking |
| check_core_stmt.nika:check_core_stmt_declared_walk | sync_claim (`Ty::Seq.is_sync`) | A-blocking in form, read only by C |
| check_decls.nika:function_as_a_value | sync_claim (`Ty::Fn.is_sync`) | A-blocking in form, read only by C |
| check_decls.nika:function_as_a_value | fails_with (`can_throw`, declared part only) | A |
| check_decls.nika:function_as_a_value | borrows (`spelled.from`) | C (lending) |
| check_core_call_described, check_core_call_on_described, check_fallible, check_pauses, check_task_pauses, check_walks:check_not_pure_because | sync_claim | C |
| check_arguments, check_core_args (runs, reads), check_core_call (code args), check_core_call_on_described, own_kept_as_a_view, check_function_kept_params, check_function_keeps, check_boundary, check_imports:a_lambda_the_promise_names, check_keep_marks | keeps | C |
| lends.nika:lends_with, lends_in_own (from check_arguments, check_arm_leaves, check_core_args, check_core_call_on, check_fields, check_function, check_references, check_takes) | keeps, borrows, by_value | C |
| check_core_call_holds, check_core_method_called, check_walks | touches_a_lock | C |
| check_doors, check_places, check_walks, order.nika:touches_described | touches, touches_known | C |
| check_core_call (NK2104) | at_once | C |
| check_walked_entries_kept, check_claims_report | requires | C |
| check_boundary, check_takes, check_function_from_params | borrows | C |
| check_boundary, check_core_args, check_core_call_on, check_core_method_changes, check_takes, check_walks | mutates | C |
| check_compare.nika:named, implements | compares, orders, equates, hashes | C |
| view_changes.nika:vc_owns, vc_methods_all, vc_view_of, vc_kept_in_places | keeps, stores, mutates | C (views pass, skipped in walk 1) |
| check_core_call_from_newly; check/mod.rs (newly_throws, keepers, newly_keeps) | fails_with, keeps against the committed ledger | C |
| check/host.rs (claim run, `computes` only), build_eval.nika:bt_may_not_run | touches, fails_with, signature, sync_claim, touches_known | C |
| check/host.rs (keep plans) | `std_ledger()` | C |
| check/host.rs:trait_findings, traits::check | sync_claim | C |
| check_core_call_on, check_core_method | twin_of | A |
| check_core_places | mixed | A |
| check_core_a_stream_call | streams | A (spelled) |
| check_calls:shape_through | ends_by_length | A (spelled) |
| check_decls, check_fallible | iterates_fallibly | A (spelled), C |
| check_core_call_on_throws_through | throws_from | A (spelled) |
| check_reads.nika:a_view_that_copies, collect_copies | copies (library, plus the check fact `copies_in_the_package`) | A |
| check_attributes | mark | C |
| everywhere (74 sites) | signature, public, traits, implementations, fields, variants, interns, described | A |

## The A-blocking reads and their ways out

**1. The thrown set types the `catch` binding `error`.** In
`check_core_flow_caught_type` it is Unknown for `?` or a given error type,
the named type for one error, `Error[...]` for several; `the_one_error`,
`several_arrive` and `Ty::Seq.fails` read the same set. The set is built
from the own inferred fails_with, code_throws, panics (`task::Crashed`) and
places (`task::OverBudget`). Walk 1 sees these columns declared only, so
today `error` is Unknown there and a method call on it stays unresolved
until the final check.

Way out: phase A records, per guarded scope, its callees and direct throws
(a fact it collects anyway); phase B closes the thrown set over the call
graph; then a small re-walk of the `catch` handler bodies only (A′) types
`error` and adds the calls made on it to B's facts. Should a handler call
a function whose thrown set it changes, A′ and the throws closure iterate:
a small fixpoint over handlers, as today's keeps fixpoint (at most 8
rounds). Reading the guarded callee set in C alone is not enough: the
methods called on `error` must reach B.

**2. `is_sync` in `Ty::Fn` and `Ty::Seq`.** Set from the own inferred sync
claim, read only by C (`a_call_that_may_pause`, `kept_calls` for the
emitter, the pause rules). Way out: phase A carries "the sync of callee K"
and C resolves it from the finished column. No fixpoint.

## Recommendation

Go on with the phases of #761. Typing in phase A reads declared, spelled
and library columns only, except the two families above: family 1 needs
the handler re-walk (A′), about 12 read sites in 8 files
(`check_core_flow`, `check_notes`, `check_kinds`, `check_may_fail`,
`check_core_pilot`, `check_core_call`, `check_core_args`, `check_core_expr`,
`check_core_stmt`, `panics`); family 2 needs a symbolic flag, 2 sites
(`check_decls`, `check_core_stmt`). Every other read is C. The large work
is moving those rules out of the walk into C, the part #761 already sizes;
this inventory adds the handler re-walk to it.
