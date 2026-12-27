Result: partial
Files: tests/compiler/tests/known/a_std_call_that_reads_a_mut_name_keeps_its_operand_proof.nika tests/compiler/tests/known/a_std_call_that_reads_a_mut_name_keeps_its_operand_proof.stdout
Commit: A known defect: a std call that only reads a `let mut` name drops its operand proof
Body: The probe of #5591 as a test program under known/, failing on this tree with NK1308 and a throw; the fix follows as its own commit and moves it into tests/.
Part: #5591
Tests: fails on the unfixed compiler, as a known defect must
Gate: green
Reviewed: 0ff3fef8ea89c1180c5aba833fad1be3b6c40caf095c57afc8378c87163b10e6
Pushed: local 58e389641572138e7a84f5728b99ae1cec97cef5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
