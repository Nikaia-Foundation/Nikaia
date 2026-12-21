Result: done
Files: tests/compiler/tests/a_raw_read_as_a_blocks_value_draws_no_warning.nika tests/compiler/tests/a_raw_read_as_a_blocks_value_draws_no_warning.stdout tests/compiler/tests/a_raw_read_as_a_blocks_value_draws_no_warning.stderr
Commit: A raw pointer's read as an unsafe block's value draws no warning: pin it with a test
Body: The issue's probe passes on HEAD ($NIKAIA_OLD run: prints 7 and no warning). It was fixed by "A list's read is Rust's own &xs[i], not index::get", 2026-12-13 22:25, five hours after the #3708 run's release commit. That commit added unused_parens to the program crate root's allow line (EMIT_PROGRAM_GLOB_SHADOWING in emit_program.nika, project_batch.nika; #3558: brackets the emitter writes are not the program's). The emitter still writes the brackets ((*(room).as_ptr().add((0) as usize)) in nikaia lower), and the allow covers them on purpose. The new test pins both shapes (block value as an argument and as a let) with an empty .stderr.
Fixes: #3740
Tests: target/bins/6147e3ca18d8/nikaia test --both-settings --filter a_raw_read_as_a_blocks_value_draws_no_warning green; fails-before not run: no saved binary predates that fix; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: emit_core_raw_place still writes the brackets, but the warning was already gone at filing time, silenced since "A list's read is Rust's own &xs[i], not index::get" by the crate root's unused_parens allow (#3558)
Owner: none
Friction: none
Disk freed: none (project-tests cache 2.0G, 16G free on /)
Reviewed: 732784a855d4ba64234bdfbfb398430368046f46195a46cdb01bff7652445fce
Pushed: local 94039a32616a0f29a55c6b80cc4dab66f3bfabbf
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
