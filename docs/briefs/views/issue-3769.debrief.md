1. **Most time:** the build cycles, five at about 10–15 minutes each. The first was spent only to confirm the issue's cause (the binary predated its own lowered change), and two were bootstrap rounds for the `?.contains` defect plus its fixpoint. Waiting on background runs without a clean wake-up also cost turns.
2. **Looked up:**
   - how the tier pass binds a `for` element (`walked`, `lent_walk` in `text_tiers.nika`);
   - that a `.drain()` loop is already tiered as not walked;
   - how tier results reach the checker (Rust `ParsedView` plumbing);
   - `check_core_view_lists_end` and its drop of a view list;
   - that a struct becomes view-holding everywhere once one view is stored in it (D5).

   The brief could have pointed at `text_tiers.nika` Stmt::For (around line 3826) and at `check_core_stmt_a_whole_list_owned`.
3. **Checks:**
   - Useful: the probe matrix (m2, m3, m4) on old and new binaries, the touched tests with `--both-settings`, and pre-push expectations, which caught two outdated tests.
   - Wasted: the first probe on a stale binary, and a `pgrep` wait loop that matched itself.
4. **Change that would have saved most:** builder.md should say that `commit.nika` ties every lowered change to `lowered.rs`, so a defect fix and a step that both relower cannot be split into two commits. Plan for one commit with both named in `Body:`.
5. **What the issue lacked:**
   - `broke I7`: the cause was unmarked. It checked out true.
   - `rules-gap`: item 3 holds about 60 `.drain()` sites and should be its own issue. Each needs its own last-use judgment and package tests.
   - `knowledge: Core | the tier pass runs before keep inference, so a decision both it and the checker make must be read from written syntax (written keep), not inferred contracts.`
6. Fact lines:
   - `Fact: Lowering | x?.contains(y) on a Vec[String] needed the checker's text_in_lists keyed at the chain's receiver; fixed in 2eccae9d, so an older binary mis-lowers it during a bootstrap.`
   - `Fact: Core | pgrep -f "PATTERN" inside a bash -c loop matches its own command line and never ends; wait on the output file instead.`
   - `Fact: Core | a struct that one loop fills with views is view-holding everywhere (D5), so a test of owned and lent struct use needs two struct types.`
7. Fact lines:
   - `Fact: Views and tiers | text_tiers.nika Stmt::For (a_taking_text_walk_here) and check_takes.nika a_taking_text_walk/check_last_walks decide D34 taking together; change both through the shared function (2eccae9d, 2026-12-14).`
   - `Fact: Views and tiers | item 3 of #3769: the 12 let-at-last-use .drain() sites are project_lower:453, sysroot_package:430, ledger_items:812, prover_walk:9254/9257, modules:988, threads:439, yaml main.nika 2565/2608/2871, yaml tests/merge.nika:46, logic_lia:1137 (2026-12-14).`
