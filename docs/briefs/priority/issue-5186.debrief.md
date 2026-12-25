1. **Most time:** a callgrind run of `check` on `libraries.nika` with `NIKAIA_NO_CACHE=1` hung until the 1-hour limit and took pre-push down with it. After that: five build cycles. One was lost to two `.nika` slips (NK1102, NK2105), and one ran on sources I was still editing. Two rounds of probes were lost to mistakes in my own probe header (bare text thrown, `task::TaskHandle`).
2. **Looked up:** where an unused value dies (`discarded`, ADR-297 D2/D3), that `std` marks a read with `returns = "from self"`, the `help: ` prefix for relayed notes, and the key of the `nikaia run` record.
3. **Checks:** the new tests on the old and new binary, 7 test filters, 22 `it` tests, clippy, pre-push and callgrind. Wasted: the hung callgrind run, and one comparison on a probe the old compiler refuses.
4. **One change:** `builder.md` should require `timeout -s KILL` and `io-method = "blocking"` on every callgrind run, `nikaia check` included, and never chain one before pre-push.
5. **Issue lacked:**
   - `rules-gap`: item 1 says a value's `cleanup` ends with the line, "as where `expr` stands alone". Alone, it runs at the function's settle point, so `let _ = c("x")` prints `work` before `clean x`, while NK1144 says "ends on this line". My report has this only in `Body:`, and its `Issue: complete` was too generous.
   - `rules-gap`: no row for reads out of a container (`xs.first()`, `m.get(k)`), a task handle, or an untyped `null`.
   - `knowledge: Probes | A parameter the body never reads is lent, so it keeps no value and stays "unused" even when marked keep.`
6. **Traps:**
   - `Fact: Measuring | Callgrind of nikaia check with NIKAIA_NO_CACHE=1 on libraries.nika hung for an hour; use a small file, io-method = "blocking" and timeout -s KILL.`
   - `Fact: Scripts | An environment variable that changes what a build accepts must be in PROJECT_DRIVE_RAN_VARS (project_drive.nika), or nikaia run reuses the earlier program.`
   - `Fact: Probes | Compare instruction counts only on a program both compilers accept; a refusal stops early and looks cheaper.`
7. **Same area** (no topic section named):
   - `Fact: Unused values and cleanups | has_an_end (check_fallible.nika) says whether a type holds a Drop or Cleanup; kept_to_end (check_facts.nika) lists names the emitter marks as read.`
   - `Fact: Unused values and cleanups | Callgrind of check on deny_warnings.nika: 178,309,743 Ir before, 178,350,972 after (2026-12-25, 0a0b341307).`
