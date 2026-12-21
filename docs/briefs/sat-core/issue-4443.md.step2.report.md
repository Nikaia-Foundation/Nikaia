Result: partial
Files: packages/logic/src/sv_xor.nika packages/logic/src/sv_pb.nika packages/logic/nikaia.derived packages/logic/nikaia.proofs
Commit: sv_xor, sv_pb: the XOR and pseudo-Boolean code read the assignment through the SAT core's accessors
Body: The solver lane's files (#4443 item 2, its own commit): the sign and open tests of `value` in sv_xor.nika (xor_take_assigned, the dense and plain row checks, xor_reason, the false literals' keys, xor_concat, xor_extend, xor_model_holds) and sv_pb.nika (the literal count, the reason literal) go through `var_value`, `is_open`, `set_value` and `var_count`. The same two sv_pb.nika hunks apply unchanged to origin/queue/solver's sv_pb.nika (#4075). No change in behaviour.
Part: #4443
Changelog: none
Reviewed: 2ab8dda1c25389e9ac4f8c49ca349aa9ad33872a35591d39f5d7efe77907c51f
Pushed: local b78b7601f1ebbf0d194ae5ae7a39488bfb0a0409
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
