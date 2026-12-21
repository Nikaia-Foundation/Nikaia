Result: partial
Files: crates/nikaia-std/src/io.rs crates/nikaia-std/src/fs.rs tests/compiler/tests/std_lists_from_io_read_and_parts_are_a_programs_vec.nika tests/compiler/tests/std_lists_from_io_read_and_parts_are_a_programs_vec.stdin tests/compiler/tests/std_lists_from_io_read_and_parts_are_a_programs_vec.stdout
Commit: io::read and Path::parts hand back a program's Vec (a block list), not a plain Rust Vec
Body: In a build a program's Vec is nikaia_std::block::List, but io::read returned std Vec<u8> and fs::path::parts std Vec<PathBuf>, so `let mut d = io::read()` handed to a `mut v: Vec[u8]` parameter was rustc "expected &mut List<u8>, found &mut Vec<u8>" (NK1343); both now return List::from(vec), the same memory. env::vars, fs::walk, read_dir already return List. Met building benches/game/reverse-complement/speed.nika.
Part: #1619
Changelog: io::read() and p.parts() results can be handed to a parameter declared Vec[u8] / Vec[fs::Path]; this was an internal error (NK1343)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Pushed: local c1bad1a025a1e1044d70f73059f4b2cc98ac0dcc
