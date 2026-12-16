1. **Most cost:** two `lower-std` rounds on a struct field fed a view. `.to_string()` drew NK1301 ("adds nothing") and NK1106 on the same expression; only `.clone()` was accepted. After that came the wait for the background comptime tests and clippy.
2. **Looked up:** `where_tools_start` is `~/.cache/nikaia/tools`, never the project. So my first `rust-toolchain.toml` probe in the project directory proved nothing. I also had to find whether `fs::Metadata` has `len` and `file_id`, and that `rustc -vV --print sysroot` does not print the sysroot. The issue named the two host functions exactly, which saved a search.
3. **Checks:**
   - Useful: the wrapper-`rustc` probe on the old binary; the fails-before run of the new test; `--filter comptime`; clippy; `cargo fmt`; pre-push.
   - Wasted: `cargo test --lib comptime_run::`, which matched no tests.
   - Ran but proved nothing: the probe with `rust-toolchain.toml` in the project directory.
4. **One change:** in builder.md, say that a module-name `--lib` filter can match zero tests, and to run it only when `grep -n '#\[test\]'` finds tests in that file.
5. **The issue:**
   - `knowledge: Core | where_tools_start() is ~/.cache/nikaia/tools (ADR-325 D1), so a project's rust-toolchain.toml never picks the toolchain and a probe of one belongs above that directory.`
   - `rules-gap: the issue did not say that rustup's directory overrides live in settings.toml and are keyed by directory, so the stamp needs the start directory too; I found that only by reasoning.`
   - Otherwise complete: the probe, the counts and the files were all right.
6. **Facts:**
   - `Fact: Core | rustc -vV's first line equals rustc --version byte for byte, and -vV with --print sysroot prints no sysroot, so a sysroot is a separate ask.`
   - `Fact: Slices | A view put into an owned struct field takes .clone(); .to_string() draws NK1301 and NK1106 together.`
