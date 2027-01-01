Result: done
Tests: the 3 new tests, `each_call_of_a_combinator_fails_with_its_own_code` and the filters handed, catch, throw, lambda, error, ledger, a_methods_, fails pass on the final compiler; the new ones with `--both-settings`; the probe prints 2, -1, 2 and its Rust has no box, `holds::` or `reopened`; full suite not run
Deviation: the builder ran into its 150 minutes in the last gate; the lead finished it
Deviation: ADR-error-sets-1 D1 (each call its own set) was not built and is the first commit
Deviation: a function returns `Entering<S>` over a trait `Held`, not `S` with `From` bounds
Deviation: Rust added in `crates/nikaia-std/src/error.rs` (`Held`, `Entering`, `Enters`, the macro for sums) and `process.rs` (`fatal_held`), for #557 / #125
Deviation: `function_value_failure_in_a_typed_channel` adapted: a `catch` around a private combinator handed code that cannot fail is NK1134, as for a `pub` one (D4)
Found: still boxed: trait methods; kept or at-once code; walks over a rule; guarded blocks and pausing handlers inside such a function; a call handing on own code together with a closure; lambdas bound by `let`
Found: `let set = sets.get(k) ?? stored.get(k) ?? { println("none") catch {}; return [] }` is refused with NK1185, plain `?? return errors` lowers
Found: with a contracts file of an older compiler the NK2402 note says a raw `from(rule)`, once, until renewed
Issue: complete
Fixes: #6300
