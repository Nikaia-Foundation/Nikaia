1. **Cost:** little. Most output went into reading the input file and both builder reports, plus an accidental `ps` dump of about 85 KB that was no use.
2. **Lookups:** that Nikaia's `a..b` includes `b` (already in Core), and that `range_spelling` accepts `// the end included` (read from the test's source).
3. **Checks:** `range_spelling::` and pre-push were both useful; the `commit.nika` dry run was cheap. I did not run the known-defect program, since only comments changed.
4. **One change:** have `drive_qa_copy` put only the failing test's panic block and the commit that last touched each named file into the input, instead of the full progress log and commit list.
5. **Issue/brief gaps:** `knowledge: Core | A new .nika file anywhere, tests/compiler/tests/known/ included, must write an inclusive for head with a trailing // the end included or cargo it range_spelling turns red.`
6. `Fact: Core | A new .nika test or known-defect program writes 0..<n, or ends an inclusive for head with // the end included, else range_spelling is red (81bcfe5311).`
7. `Fact: none`
