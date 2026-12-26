Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_name_of_either_kind_is_lent_to_a_parameter_handed_back_and_read_again.nika tests/compiler/tests/a_name_of_either_kind_is_lent_to_a_parameter_handed_back_and_read_again.stdout
Commit: A name of either kind of text is lent to a keeping parameter when it is read after the call
Body: Met while building #5253: one new call in scripts/drive.nika made the text pass see drive_operand's result as a view or text of its own, and six calls of drive_short elsewhere in the file were then refused with NK2105. Cause traced: flow_args (text_tiers.nika) lends an argument read after the call to a parameter that keeps its text (#716) only where the name holds nothing but text of its own; a name of either kind was moved. It is now lent too, as `either(&name)`, with no copy.
Part: #5253
Gate: green
Changelog: A name holding a view or text of its own, per value, may be read again after a call that hands its parameter back or stores it in a value that stays (was NK2105).
Reviewed: e9c22ebf918a2ddb8c567660febe568e649511bf386c15e2c2188dff9567487a
Pushed: local c49c957cead26319db195ea188b9d8d3bee45d69
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
