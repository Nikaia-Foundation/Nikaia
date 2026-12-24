**(1) Cost:** waiting on long cycles. The `unproved-checks` listing took about 2:40 per run and I ran it twice, once only to re-filter its output.
**(2) Lookups:** which lines in the listing were new. The gate names counts per file, not lines, so I matched them against the branch diff.
**(3) Checks:** `unproved --check`, `it contracts::`, three `tests/compiler` filters, the `lower-std` fixpoint, clippy, fmt and pre-push all ran. None found a further fault; the second full unproved listing was the avoidable cost.
**(4) One change:** `scripts/unproved.nika --check` should print the file and line of each site in a grown file, or the QA brief should say to save the listing to a file on the first run.
**(5) Issue:** complete (the order was the QA brief and its input, not an issue).
**(6)**
Fact: Core | A change to what makes a touch set unknown also changes `std`'s inferred entries, so run `cargo test --profile fast -p nikaia --test it -- contracts::` and update `crates/nikaia-std/std.contracts`.
Fact: Core | A change to `crates/nikaia-compiler/src/*.nika` runs `nikaia run scripts/unproved.nika -- --check` before its commit; `pre-push.nika` does not catch a new unproved index or overflow.
Fact: Core | A `match` guard such as `path.len() == 2` did not prove `path[1]` in `source_place.nika`; `path.get(1) ?? return null` adds no unproved check.
**(7)** Fact: none
