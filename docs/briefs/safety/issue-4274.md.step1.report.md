Result: partial
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_std_struct_keeps_a_duration_parameter_whole.nika tests/compiler/tests/a_std_struct_keeps_a_duration_parameter_whole.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: views: a library type that is copied and tethers no view holds no text (NK2302 refused a time::Duration parameter kept in a std struct)
Body: In a package within std a struct with a field of text holds views, and a method that put a time::Duration parameter into a copy of its value and handed that back was refused with NK2302 ("hands back a view of `span`"): rsrc_textless knew no library type, so every one counted as holding text. A type of the library's ledger that copies (Rust's Copy) and tethers no view now holds no text. Met building process::Command (#4274). Test fails before (refusals: 1) and passes after.
Part: #4274
Reviewed: 1a8709d451924e93caea42d99dbc75d3a4892750d4721b479ac56d526e17e28f
Pushed: local 71a4b2f42dc01ad0178c82495bc8830c721f2e3b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
