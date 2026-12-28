Result: done
Tests: the issue's probe prints `1` (NK2108 on the unfixed compiler); the known defect `a_boxed_part_an_arm_assigns_goes_back_to_the_place` was refused on the unfixed compiler, passed with `nikaia test --known` and moved into `tests/`, then was extended with guard, `for mut`, rotated and mixed parts; new refusal test `a_boxed_part_assigned_and_still_out_is_refused` was blessed and passes; 263 related `tests/compiler` programs with `--both-settings`: 263 passed, 0 failed; the full suite was not run
Gate: green
Deviation: added a second test for the refusals that must stay, which the work order does not ask for; clippy's exit code was only confirmed (0) after the commit, since my first filter cut its output off
Found: a part taken and given back in a `match` nested in another arm is refused, unboxed parts too, on the unfixed compiler: `enum In { A(Vec[i64]), B }` / `enum Out { X(In, i64), Y }` / `fn nested(mut t: Out, mut all: Vec[Vec[i64]]) {` / `match t {` / `Out::X(left, _) => {` / `match left {` / `In::A(a) => {` / `all.push(a)` / `a = [1, 2]` / `},` / `else => {},` / `}` / `},` / `else => return,` / `}` / `}` / `fn main() throws {` / `let mut all: Vec[Vec[i64]] = []` / `let mut t = Out::X(In::A([1]), 2)` / `nested(t, all)` / `println(all.len())` / `}`, run with `nikaia run`: NK2108 "`t` is left without `left`: it was taken out and never given back.", expected `1` (Part I 6.5); cause not traced
Found: an arm of `match self` in a `mut self` method cannot take a part and assign it, while `match self.kind` can, on the unfixed compiler: `enum In { A(Vec[i64]), B }` / `impl In {` / `fn change(mut self) -> Vec[i64] {` / `match self {` / `In::A(l) => {` / `let mine = l` / `l = [5, 6]` / `return mine` / `},` / `else => return [],` / `}` / `}` / `}` / `fn main() throws {` / `let mut t = In::A([1])` / `println(t.change().len())` / `}`, run with `nikaia run`: NK1105 "You're assigning a `Vec[i64]` of its own to something that holds a view of a `Vec[i64]`." and NK1104 "You're returning a view of a `Vec[i64]`, but the function is declared to return a `Vec[i64]` of its own.", expected `1` (Part I 6.5); cause not traced
Needs: none
Changelog: A part of a recursive type (`left` of `Tree::Node(left, n)`) that an arm takes out of a `mut` parameter and assigns again is given back; it was refused with NK2108.
Issue: wrong I7, the traced function was right but its reason was not: an arm in place opens the box where it is, so the assignment needs no box written around its value
Owner: none
Comment: none
Friction: the first `lower-std` ran past the 10-minute foreground limit while a build of the driver's `target/check-run/suite.sh` was running on the same machine
Pushed: local d1c4d1eff393a43318ba5ff8b3bd6f0b75bd6597
Commit: A boxed part an arm assigns goes back to the place it was taken from
Files: tests/compiler/tests/known/a_boxed_part_an_arm_assigns_goes_back_to_the_place.nika tests/compiler/tests/known/a_boxed_part_an_arm_assigns_goes_back_to_the_place.stdout crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_boxed_part_an_arm_assigns_goes_back_to_the_place.nika tests/compiler/tests/a_boxed_part_an_arm_assigns_goes_back_to_the_place.stdout tests/compiler/tests/a_boxed_part_assigned_and_still_out_is_refused.nika tests/compiler/tests/a_boxed_part_assigned_and_still_out_is_refused.stderr
Fixes: #5316

> A part of a recursive type (`left` of `Tree::Node(left, n)`) that an arm hands on and then assigns now goes back to the `mut` parameter. The issue's probe prints `1`; at HEAD it was refused with NK2108. This finishes "a boxed part of a `mut` parameter handed on and then assigned is refused" (#5316), and nothing is left of it.
> 
> **Cause:** `parts_given_back_in_place` in `check_reads.nika` treated every boxed part as impossible to give back in place. The traced reason, that no box is written around the assigned value, turned out not to hold. The arm already opens the box where it stands, so taking the value out and writing a new one both work. The fix removes that exception; no Rust was written by hand.
> 
> **Checks:**
> - **Known defect:** I committed it first. It was refused on the unfixed compiler, and `nikaia test --known` moved it into `tests/` after the fix. It covers wrapping a part in itself, swapping two parts, a part inside a part, a nullable part and a field. I then added guards, `for mut`, and a part used in a new whole.
> - **Refusals:** a second new test pins that a boxed part is still refused with NK2108 when it is given back on one branch only, when only another part is assigned, or when it is assigned before it is taken.
> - **Test runs:** 263 related tests pass under both settings. Pre-push is green, including its 1334 expectation tests, and so is clippy.
> 
> **Also broken, not fixed:** both of these fail for unboxed parts on the unfixed compiler too, so they are separate defects. I did not look for their causes.
> 
> 1. A part taken and given back in a `match` inside another arm is refused with NK2108 ("`t` is left without `left`"):
> ```nika
> enum In { A(Vec[i64]), B }
> enum Out { X(In, i64), Y }
> fn nested(mut t: Out, mut all: Vec[Vec[i64]]) {
>   match t {
>     Out::X(left, _) => {
>       match left {
>         In::A(a) => {
>           all.push(a)
>           a = [1, 2]
>         },
>         else => {},
>       }
>     },
>     else => return,
>   }
> }
> ```
> 
> 2. The same thing in `match self` of a `mut self` method is refused with NK1105 at the assignment and NK1104 at the `return`, while `match self.kind` works:
> ```nika
> impl In {
>   fn change(mut self) -> Vec[i64] {
>     match self {
>       In::A(l) => {
>         let mine = l
>         l = [5, 6]
>         return mine
>       },
>       else => return [],
>     }
>   }
> }
> ```
> 
> **Left uncommitted:** `packages/db/nikaia.lock` and `tests/compiler/nikaia.lock` show as modified. The only change is the recorded toolchain, from rustc 1.101.0 to this machine's 1.100.1. Test runs here probably wrote it, and it should not be committed.
