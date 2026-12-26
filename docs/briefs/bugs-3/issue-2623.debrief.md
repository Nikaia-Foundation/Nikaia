1. **Cost:** waiting on `lower-std`. The cold ledger pass ran over 10 minutes in the foreground, I mistook it for a loop, killed it and restarted, and that restart stopped on an NK2105 in my own code. Next were the wide test filters, run three times: a wrong `--skip`, an interruption, then the full run.
2. **Looked up:** the real path of `tiers.nika`; how `text_tiers.nika` (14,600 lines) splits `source_of`, `place_of` and `inner_list`; the bodies of #980, #3120 and #1167, which I fetched with `gh api`; ADR-text-representation-v2 D12 and D16.
3. **Checks:** 23 probes on old and new binaries, 4 new tests at both settings, 12 `tests/compiler` filters, `it` filters, clippy, pre-push (994 expectations). Wasted: the `--skip` run, `lower-std` in a copy without `--sysroot`, and the `null`/`option`/`lock` filters, which overlap with expectations.
4. **One change:** builder.md should say the first `lower-std` after a checker or tier change runs 10+ minutes cold, so always start it in the background, and drop `--skip` from its `nikaia test` advice.
5. **Issue:**
   - `wrong I7`: the cause holds, but its path `crates/nikaia-std/src/compiler/tiers.nika` does not exist; the file is `crates/nikaia-compiler/src/tiers.nika`.
   - `rules-gap`: it asks for one commit per neighbour, though #2623, #980 and #1167 share one lookup and went in as one commit.
   - `knowledge: Lowering | A tier change to container_of also needs source_of (past ??) and bind_bare_payload (match beside null), or the list loses its link when read back.`
6. **Traps:**
   - `Fact: Core | nikaia test has no --skip; a call with it exits with a usage error and runs no test.`
   - `Fact: Lowering | lower-std run inside a copied tree writes to the checkout its binary was built from unless --sysroot COPY/crates is given.`
   - `Fact: Core | Test runs may rewrite the toolchain line of nikaia.lock files (tests/compiler, packages/json); leave them out of the commit.`
7. **Next builder:**
   - `Fact: Text tiers | whole_list, inner_list and list_put_into in text_tiers.nika find the declared list a value is, sits in or copies; extend these, not source_of alone.`
   - `Fact: Text tiers | 388 text and 395 list filter tests passed on 2026-12-23, on the tree committed as d26b08d3.`
