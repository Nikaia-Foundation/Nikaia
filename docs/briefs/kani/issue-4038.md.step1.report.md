Result: partial
Files: tests/compiler/tests/known/kani_mode_leaves_out_what_its_callers_prove_and_builds_a_block_vec.nika tests/compiler/tests/known/kani_mode_leaves_out_what_its_callers_prove_and_builds_a_block_vec.stdout
Commit: Known defect: Kani harness of a function with a Vec[u8] parameter does not build and is not sound
Body: The probe of #4038 as a known defect: `lower --kani` of a helper whose pushes its caller's room proves, a function with a derived precondition, and one with a block `Vec` parameter; today all three get a harness and the Vec one spells a std `Vec`.
Part: #4038
Reviewed: 99986394d380c579026c5034638aa943aab1fafd1d7647af70e002e4c05934d9
Pushed: local f288b3c9de6fe2169a1691d1856cc68f680a52b6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
