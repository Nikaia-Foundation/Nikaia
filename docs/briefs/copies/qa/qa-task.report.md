Result: done
Tests: `cargo test --profile fast -p nikaia --test it -- specification:: nullable::` gave 63 passed, 0 failed; clippy and `pre-push.nika` on the staged files were green; the rest of the short checks was not rerun.
Gate: green
Deviation: besides re-recording the baselines, I added `struct Template {}` to the `impl Template` example in `20-nikaia-advance.md`, so the block still lowers and now compiles.
Found: `impl` on a `grammar` name is refused with "error[NK1135]: There's no type called `Template`." (help: "declare `Template` with `struct` or `enum`"), and the binary before cfb2d8d926 gave "error[NK1343]: Internal compiler error."; probe: `grammar Template { rule main -> i64 = "x" -> { 1 } }` with `impl Template { pub fn hello(self) -> i64 { 1 } }` and `fn main() {}`.
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the two specification tests print both whole baselines as single lines on failure, so the COMPILES.txt difference had to be extracted with a script.
Pushed: local f8195075692809a8c80e42abd6c004d3dec707ce
Commit: The plain-tail test's `first` is `pub`, so its copy stays owned
Files: docs/specification/20-nikaia-advance.md tests/specification/COMPILES.txt tests/specification/EXPECTED.txt crates/nikaia/tests/it/nullable.rs

> The three red tests now pass: `specification::` and `nullable::` ran 63 passed, 0 failed. `cargo fmt`, clippy and the pre-push checks on the staged files are green. I did not rerun the rest of the check; the driver does that. Nothing is pushed.
> 
> **Spec baselines (commit `7af8ececa1`)**
> - **Cause:** `cfb2d8d926` ("`str` is refused wherever a type is written") also started checking the type an `impl` is for. Spec blocks that `impl` an undeclared type now get NK1135.
> - **`20-nikaia-advance.md`, `impl Template`:** I added `struct Template {}` to the example. It now compiles; it was recorded as refused by rustc before.
> - **Two other blocks:** they were already refused and now report NK1135 instead of NK1245, so I only re-recorded them.
> 
> **`nullable` test (commit `f819507569`)**
> - **Cause:** the lane's new NK1350 rule warns when a function returns a copy that every caller only reads. The test's `first` does exactly that.
> - **The warning is right:** `nikaia fix` applies its repair and the program prints the same output.
> - **What I changed:** I marked `first` as `pub`, which the rule leaves alone. The test still returns an owned text copy as its plain tail and still asserts no findings.
> 
> **Seen on the way:** `impl` on a `grammar` name was already broken before `cfb2d8d926`. The older binary passed `check` and then failed with NK1343 (internal compiler error); it is now refused with NK1135, whose help suggests only `struct` or `enum`.
> 
> ```nika
> grammar Template {
>     rule main -> i64 = "x" -> { 1 }
> }
> impl Template {
>     pub fn hello(self) -> i64 { 1 }
> }
> fn main() {}
> ```
