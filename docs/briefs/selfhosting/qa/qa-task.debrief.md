**(1) Biggest cost:** waiting on the rebuild after touching a `std` runtime `.nika` (over 10 minutes), then a second ledger refresh. The refresh had to be run again because `suite.log` showed only warnings, not the build error.

**(2) Lookups:** that `ledgers.nika -- --refresh` hides the failing build's error among the `NK1261` warnings, and that the `comptime` parse program is written by `gr_main` in `grammar_decode.nika`.

**(3) Checks:**
- Useful: the fails-before run, `unproved --check`, the ledger refresh, clippy, pre-push.
- Of little value: `it grammar` (94 tests), since `tests/build-time` through the refresh already covered the path.
- Not run: `ledgers --check` and the work gate, left to the driver.

**(4) One change:** have `scripts/ledgers.nika` print the `error` blocks of a failed directory under `failed DIR`, not the whole warning stream.

**(5) What the input lacked:**
- `rules-gap`: the QA input had no error text for the failed `tests/build-time` build.
- `knowledge: Core | A failed directory in ledgers --refresh is diagnosed by copying it beside a link to crates/ and running nikaia build there, then searching for "^error".`

**(6) Traps:**
- `Fact: Lowering | A change to the parser state a grammar declares must reach every caller of a generated parser, including gr_main in grammar_decode.nika (comptime), not only emit_grammar_context and grammar.rs (faf96fe3db, fixed 0a0a4de9).`
- `Fact: Core | A run_in_background command without an explicit timeout can be stopped at 10 minutes, so give a cycle that re-proves std timeout 3600000.`

**(7)** `Fact: none`
