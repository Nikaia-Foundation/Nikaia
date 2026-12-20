1. **Cost:** Almost nothing. The run took about 6 tool calls. The most time went on finding the right input file, because the brief's path (`docs/briefs/priority/qa-input.txt`) did not exist. It was in `docs/briefs/wasm/`.
2. **Lookups:** Only the input path. The Core facts already said the brief's own path text can differ from the real one. The NK1383 rule (no `len()` on text, ADR-320) was in the refusal's own help text, so I looked up nothing else.
3. **Checks:** I ran `nikaia test --filter wasm_entry_point_that_touches_a_file` once, and it passed. I ran the `commit.nika` dry run and then the real commit. I did not run `pre-push.nika`. None of the checks I ran was wasted. I did not run `nikaia fmt` on the edited `.nika` file. The change was one `if` line and it kept the file's formatting.
4. **Change:** `drive_qa_copy` should write the lane's real `qa-input.txt` path into the template (`docs/briefs/wasm/qa-input.txt`). The template now says `wasm/qa-input.txt`, but a Core fact warns that the path text can differ, so the driver should state the actual path.
5. **Issue:** `complete`. The input held the failing test output with the exact NK1383 refusal. The fix needed nothing else.
6. **Traps:**
   - Fact: Core | A test program that calls `.len()` on a `String` (for example `exe.len() > 0`) fails with NK1383 before it runs, and it shows up as a "FAILED" program whose stdout diff ends with the refusal. Write `is_empty()` or `.bytes.len()`.
   - Fact: Core | `commit.nika` refuses a report that has `Fixes: none`. Leave the line out.
7. Fact: none
