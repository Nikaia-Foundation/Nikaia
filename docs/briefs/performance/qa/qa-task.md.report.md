Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_merge_check.nika tests/compiler/tests/drive_merge_check.stdout
Commit: drive: an unproved check whose nikaia the kernel killed runs again, alone
Body: The unproved step failed with "nikaia check failed, exit -1" (kernel memcg kill at 4.2 GB, dmesg); the rerun-alone rule matched only cargo's "signal: 9, SIGKILL". The other red step, examples::no_example_is_neither_run_nor_declared, was an untracked examples/http/target left from the move to packages/http: removed from the checkout, no commit.
Pushed: local e76b2532cde0bca7a6a0aab38e37277a77208bf5
Tests: unproved.nika --check alone current (compiler 964/958/3); it examples::no_example ok; tests/compiler --filter drive_ 54 passed; drive_merge_check fails without the fix; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The driver runs the unproved check again, alone, when the kernel killed its compiler for memory beside the other steps.
Issue: complete
Owner: none
Friction: a checkout that once built examples/http keeps its untracked target/ after the move to packages/http, and it turns examples::no_example_is_neither_run_nor_declared red (other lanes' checkouts: rm -rf examples/http)
Disk freed: 5.6 MB (examples/http)
Reviewed: 0f91486fc31f82f2a9e831776033a1e17e32d6aa7667687a6cd02d6d6d2fca00
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
