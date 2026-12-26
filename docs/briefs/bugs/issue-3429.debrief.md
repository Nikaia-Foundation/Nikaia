1. **What cost the most:** two small slips, about two turns each. My first try handed `fs::read` an absolute path under `fs::Root::Dir(".")`, and the runtime refused it with "the name leaves the root". Before that, a test with no `.stdout` printed only `ok`, so I needed `--bless` to see the error.
2. **What I looked up:** whether `std` has a lossy byte read and how to send a child's output to a file. The answers are `Bytes::text_lossy`, `fs::read`, and `stdout: process::Stream::File(..)` on `process::run`. Both are in `crates/nikaia-std/std.contracts`, not in `crates/nikaia-compiler/src/`.
3. **Checks run:** the new test before and after the fix, the 12 `commit_` tests, `pre-push` and the commit dry run. One check was wasted: `nikaia fmt --check` on script files. HEAD's scripts aren't in `fmt` style either, so it told me nothing.
4. **One change that would have saved the most:** builder-facts Core should say that the `nikaia fmt` rule covers only `crates/nikaia-compiler/src/*.nika`, not `scripts/` or tests.
5. **What the issue lacked:**
   - The suspected cause turned out right, so no `wrong I7`.
   - `knowledge: Scripts | process::run throws on child stdout that is not UTF-8, so a script reading such output sends it to a file with stdout: process::Stream::File(path) and reads it back with fs::read(name, root).text_lossy().`
   - The probe gave the bytes but no command to build them. That is minor and no rule asks for it, so I count the issue complete.
6. **Traps the next builder will meet:**
   - `Fact: Core | fs::read, fs::write and the other fs calls take a name relative to the Root they are given, so an absolute path under fs::Root::Dir(".") is refused with "the name leaves the root"; pass the scratch Root and a bare name.`
   - `Fact: Scripts | A test program in tests/compiler with no .stdout only reports ok, so run it once with --bless to see what it prints.`
   - `Fact: Scripts | A test can write bytes that are not UTF-8 into a file with process::run("printf", ["\\377"]; stdout: process::Stream::File(path)).`
7. **Work area (scripts/commit.nika):**
   - `Fact: Scripts | commit.nika's tests are tests/compiler/tests/commit_*.nika (12 tests, run with nikaia test --filter commit_ in tests/compiler, all green on 2026-12-15 at 56fa8166), and each builds a temporary git repo with fs::scratch.`
