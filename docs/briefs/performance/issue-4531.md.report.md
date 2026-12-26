Result: done
Files: crates/nikaia-std/src/io.rs crates/nikaia-std/src/runtime/byte_lines.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/byte_lines.rs tests/compiler/tests/byte_lines_reads_a_line_of_many_reads_past_its_cap.nika tests/compiler/tests/byte_lines_reads_a_line_of_many_reads_past_its_cap.stdout benches/vcf/README.md
Commit: io::byte_lines and io::read_line search a long line for its end once, not once a read
Body: After every 64 KiB read the newline was searched for from the line's start, quadratic in the line; the reader now keeps how far it has searched, and byte_line_cut takes it as `searched`. io::read_line used the same buffer with the same defect and is fixed with it. The head of a line over its cap is a view of the buffer instead of a copy, which halves the memory. The cost is 7 instructions a short line. The fix is in Held (io.rs, existing Rust); it adds the Rust functions searched, take_after_a_read, take_cut and take_over_cap, the last three mostly take_byte_line split (for #557 / #125).
Fixes: #4531
Tests: the issue's probe (300 MiB #CHROM line, cap 256 MiB, nikaia-vcf at opt-level 3): 35.97 s / 514 MB before, 0.34 s / 258 MB after (through a pipe 0.39 s / 258 MB), same output; io::read_line over 64 MiB 1.58 s before, 0.07 s after. Callgrind, nikaia-vcf over a 16 MiB unended line: 352,094,060 to 99,469,884 instructions; over 20,000 short records 10,458,556 to 10,599,664 (+1.3 %). New test byte_lines_reads_a_line_of_many_reads_past_its_cap passes; it pins the output only and was not run on the unfixed compiler, where it is expected to pass too, since the defect was cost, not output. New unit test in byte_lines.nika (nikaia test --std --filter line: 26 passed). tests/compiler filters byte_line, read_line, lines, not_text, standard_input, stdin green, byte_lines_ also with --both-settings; clippy green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: io::byte_lines and io::read_line take time linear in a line's length: a 300 MiB line past a 256 MiB line_cap: is read in 0.34 s instead of 36 s, and in 258 MB instead of 514 MB, since LineTooLong's head is a view of the buffer and no longer a copy.
Issue: wrong I7: both suspects were false (no small-step growth, no byte-by-byte drop); callgrind named memchr, 72 % at 16 MiB, searching again from the line's start after each read, as the second comment said; the 514 MB was a copy of the head
Comment: #4531 Instructions of the test's line (callgrind, a 3 MiB line past line_cap: 100, printing its length): 1,635,309 before, 1,703,630 after; a line far over a small cap was dropped as it came and never quadratic. The quadratic case is a line up to its cap: 16 MiB under a 256 MiB cap went from 352,094,060 to 99,469,884.
Friction: none
Disk freed: scratch directory removed; target/nikaia-project-tests 3.9G, 11G free on /; new cache entries over 100 MB: none
Reviewed: 9f9b0ba33d45734867732e7c6e13af86a6e68837317779e7152ba30649e0224e
Pushed: local f46be299307b4f040cee90d0e05209e6e8e1bf9b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
