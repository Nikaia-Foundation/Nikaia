1. **Most time:** working out how the build's `environment` setting reaches the emitter. I traced `ProjectWords`, then `Settings::of`, the static switch in `contracts`, `EmitContractsBuild` and finally `EmitState`, over about 8 reads. After that, the one `lower-std` + build cycle (about 10 minutes, waited in the background).
2. **Looked up:**
   - how `crates/unsafe/*` crates are laid out (own `[workspace]`, own `Cargo.lock`, `check-unsafe-crates.sh`, Miri runs);
   - that ADR-218 keeps no list of crates;
   - where `nikaia_std::env` Rust and `runtime/env.nika` meet (Rust re-exports the lowered `crate::runtime::*`);
   - that `process::exit` is not reachable from Nikaia before `main` (exit is the `process::Exit` throw);
   - the test pattern of lowering a program and counting a string in it (`a_proved_check_is_dropped_by_default`).
3. **Checks:**
   - Useful: the hand setuid and setcap runs, fails-before on the old binary, the lowered-hash fixpoint, unit tests, clippy, pre-push.
   - Wasted: the first probe of the f-string line before `lower-std` (NK1343, the expected missing function).
   - Wasted: `cargo test --lib contracts:: emit::` with two filters, which printed nothing and had to be run again one filter at a time.
4. **One change:** the issue could have named the data path: "the emitter reads `contracts::ENVIRONMENT_UNTRUSTED`; carry it through `EmitContractsBuild` into `EmitState`".
5. **What the issue lacked:**
   - `wrong I3`: it says `child-usage` declares its C call `extern "C"` without `libc`, but `child-usage` depends on `libc`.
   - `knowledge: Lowering | A build setting reaches the emitter as a field of EmitContractsBuild (Nika), filled in emit/mod.rs from Build or a contracts static, then copied into EmitState.`
   - `knowledge: Core | A runtime stop before main (eprintln + exit) must be Rust in nikaia-std; only its text can be a runtime/*.nika function.`
6. **Facts for the next builder:**
   - `Fact: Core | cargo test takes one name filter; a second positional filter matches nothing and prints no "test result", so run one cargo test per module.`
   - `Fact: Probes | A new pub fn in crates/nikaia-std/src/runtime/*.nika is NK1343 "cannot find function" in any probe until lower-std and a build have run.`
   - `Fact: Core | The container runs as root, so a setuid hand check works: chown nobody + chmod u+s on a built binary, started by root, sets AT_SECURE, and setcap is installed.`
