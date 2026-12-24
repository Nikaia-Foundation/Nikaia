Result: partial
Files: tests/compiler/tests/the_inner_nodes_of_a_cast_chain_have_their_own_place.stdout tests/compiler/tests/the_inner_nodes_of_an_operator_chain_have_their_own_place.stdout tests/compiler/tests/the_lambda_after_async_has_its_own_place.stdout
Commit: Record the `ledger` pass in the three tests of a node's own place
Body: The tests print the steps of every walk; #5023 added the `ledger` pass before the `check` one, so each place stands twice. They were red on HEAD.
Part: #5022
Gate: green
Reviewed: 8cba68af3be232353f283e5cf148cd6c0093599205154c76b52893a15eec5b17
Pushed: local d87f6022cbe743087444ad8127a32ac5856f491c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
