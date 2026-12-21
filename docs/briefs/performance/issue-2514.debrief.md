1. **What cost the most.** Finding how the `--tethers` report and the LSP reach the check facts. `ExplainHost::explain_report` and `Lsp` in project.rs are Rust, `tethers_report` and `LspHost` are Nikaia, and neither had a way to get the `CheckFacts` of one unit. I had to add `checked_unit` and `ExplainHost::propagation`. Next came the slice forms in the test programs. `line[m + ";".len()..]` drew NK1191 and `line[4..]` drew NK1214, so both became `line.after(m.end)`, and that cost a test cycle.
2. **What I looked up.** Where each give or reuse is decided: `check_core_stmt_given_cut`, the `replaced_assigns` site, `replaces_at_last_use_said` in check_takes.nika, and `replaced_in_place` in check_core_method.nika. I also looked up the LSP position helpers (`lsp_position`, `lsp_offset`) and how existing `lsp_*` tests frame their transcripts. The brief could have named all of these.
3. **Checks run.**
   - Both new tests, run against HEAD and against the old binary; both failed on the old one.
   - The `a_changed_cut*`, `a_changed_trim*`, `text_replace*` and `a_source_read_after*` tests with `--both-settings`.
   - The `project::` unit tests, clippy, fmt, pre-push, and the lower-std fixpoint.
   - One test run was wasted on the slice forms that today's compiler refuses.
   - Re-blessing five `lsp_*` `.stdout` files was necessary but unforeseen.
4. **One change.** The brief should list the sites where the facts are recorded, and say that a new LSP capability changes the `initialize` answer in every `lsp_*` test.
5. **What the issue lacked.**
   - `broke I3`: the issue named no files. The four fact sites, project.rs `ExplainHost`/`Lsp`, and lsp.nika's dispatch would have saved the search.
   - `knowledge: Core | adding a capability to lsp.nika's initialize changes the stdout of every lsp_* test, which must be re-blessed.`
6. **Traps for the next builder.**
   - `Fact: Core | A new LSP capability changes the initialize answer, so re-bless lsp_definition, lsp_diagnostics, lsp_diagnostics_unopened, lsp_diagnostics_unsaved and lsp_lifecycle .stdout.`
   - `Fact: Slices | In test programs write line.after(m.end), not line[m.end..] or line[4..], which today draw NK1191 and NK1214.`
7. **For the same work area.**
   - `Fact: Ledger and bounds proofs | CheckFacts.narrated (check_facts.nika) holds (byte start, text) for each give and in-place replace; tether::narrated_lines/reuses_report print it, and project.rs ExplainHost::propagation and checked_unit reach it (2026-11-22, a53a5b67).`
   - No figures were measured.
