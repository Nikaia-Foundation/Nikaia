Result: done
Tests: `nikaia test --both-settings` on `tests/compiler` with filters around trees, boxes, owned versions, cleanups and tail calls: 589 passed, 0 failed; pre-push expectations: 1416 tests green; `cargo test --test it -- specification:: ledger_ contracts:: units::`: 138 passed; `nikaia test --known --filter a_struct_tree`: 1 now passes and moved into `tests/`; the probe prints 0 and 41 (before 30 and 41) and `--reuse` reports `n.left` and `n.right` reused; callgrind with `--release`: probe 250,842 to 248,540 Ir, the same program at depth 16 60,894,561 to 35,732,043 Ir; full suite not run
Gate: green
Deviation: a separate first commit makes D36 ask for a `Drop` as well as a `Cleanup` (`has_an_end` in `rebuilds.nika`), because a struct tree with its own `Drop` needed it; its pre-push was red on `lowered-digest` and `lowered_digest_names_its_set` alone, from partial staging, and `commit.nika` then wrote the right digest; `--reuse` also lists fields written by name alone
Found: a `Drop` inside an enum variant's payload is not seen by `has_an_end` or `cleanup_of` (`item_fields_of` reads only struct fields), so the tree is handed over and its cleanup runs early: with `pub enum Tree { Leaf, Node(Tree, Tag) }`, `impl Drop for Tag` and `let t = made()  let u = inc(t)  println("made")` the program prints `end 1` before `made`, and after it once `t` is read again; `moved_tree_with_an_end` says such a tree gets new boxes, but `--reuse` prints `in main, reused: `grow` works in the memory of `t``
Found: a struct tree cannot put a child back as it is, even with `keep`: `fn ins(keep t: Node?, k: i64) -> Node?` with `n => Node { value: n.value, left: ins(n.left, k), right: n.right }` gives `error[NK2106]: `n.right` is stored in `Node.right`, but `n` is only borrowed here.` and `warning[NK1334]: `t` is marked `keep`, but `ins` never keeps it.`; the enum form works
Needs: none
Changelog: A tree or list written as a struct with optional children of its own type (`left: Node?`) is now rebuilt in its own memory when the old one is not read again, and a value with a `Drop` no longer ends early inside such a call.
Issue: complete
Owner: none
Comment: none
Friction: a first build cycle was lost because `lower-std` refused `field.value ?? expr` in `reuse_report.nika` and I had chained the compiler build behind it without stopping on the error; `scripts/warnings.nika` also outlasted the 120 s foreground limit
Pushed: local e8b258ac36ef0b8d8225a7dbb3d19c4dfe18393c
Commit: A tree of structs with optional children is rebuilt in its own boxes (Fixes #5019)
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/rebuilds.rs crates/nikaia-compiler/src/rebuilds.nika tests/compiler/tests/owned_tree_with_a_drop.nika tests/compiler/tests/owned_tree_with_a_drop.stdout crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/rebuild_trees.rs crates/nikaia-compiler/src/lowered/reuse_report.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/rebuild_trees.nika crates/nikaia-compiler/src/reuse_report.nika docs/specification/adr/adr-views-v5.md tests/compiler/tests/a_struct_list_rebuilt_by_a_loop_works_in_its_own_boxes.nika tests/compiler/tests/a_struct_list_rebuilt_by_a_loop_works_in_its_own_boxes.stderr tests/compiler/tests/a_struct_list_rebuilt_by_a_loop_works_in_its_own_boxes.stdout tests/compiler/tests/a_struct_tree_rebuilt_by_value_reuses_its_boxes.nika tests/compiler/tests/a_struct_tree_rebuilt_by_value_reuses_its_boxes.stdout tests/compiler/tests/check_reuse_struct.nika tests/compiler/tests/check_reuse_struct.stdout tests/compiler/tests/owned_struct_tree_places.nika tests/compiler/tests/owned_struct_tree_places.stdout tests/compiler/tests/owned_struct_tree_reuse.nika tests/compiler/tests/owned_struct_tree_reuse.stderr tests/compiler/tests/owned_struct_tree_reuse.stdout tests/compiler/tests/owned_struct_tree_with_an_end.nika tests/compiler/tests/owned_struct_tree_with_an_end.stdout

> "A tree written as a struct with optional children allocates a new box for every node it rebuilds" (#5019) is done, in two local commits that are not pushed. The second one says `Fixes #5019`.
> 
> **What works now**
> - **The probe:** it prints `0` and `41` (it was `30` and `41`), and `--reuse` reports the boxes of `n.left` and `n.right` as reused.
> - **Known defect:** `nikaia test --known` moved its test into `tests/compiler/tests/`. ADR-views-v5 D36 now describes the struct form beside the `enum` form.
> - **The issue's cases, each in a test:**
>   - A field read twice gets a new box.
>   - A tree read again after the call is lent, so its nodes get new boxes.
>   - A struct with a cleanup of its own gets new boxes.
>   - A child that is `null` on one side reuses its box.
> - **Long lists:** a list of two million structs is rebuilt with no allocation and no deep stack.
> 
> | callgrind, `--release` | before | after |
> |---|---|---|
> | the probe (depth 4) | 250,842 | 248,540 |
> | the same program at depth 16 | 60,894,561 | 35,732,043 |
> 
> **How I checked it:** the 589 related `tests/compiler` programs pass under both settings, and so do the 1,416 expectation tests. `clippy` and `pre-push` are clean. My stress programs give the same results on the old and new compiler.
> 
> **Built beyond the issue**
> - **`Drop` fix, its own commit:** D36 keeps a value with a cleanup lent, but the compiler only looked for `Cleanup`, not `Drop`. A list whose elements have a `Drop` ended them too early, and an `enum` tree with its own `Drop` failed in rustc (NK1343).
> - **`--reuse`:** it now also lists fields written by name alone (`Node { value, left, right }`).
> 
> **Limits:** an arm that uses `n` whole, or has a guard, still makes new boxes. So does a field that is looked into, such as `n.left?.value`.
> 
> **Also broken, not fixed**
> 
> 1. A cleanup inside an `enum`'s variant is not seen, so the tree is handed over and the cleanup runs too early. `has_an_end` and `cleanup_of` read only struct fields. This prints `end 1` before `made`; if `t` is read again later, it comes after. The existing test `moved_tree_with_an_end` says such a tree gets new boxes, but `--reuse` shows its boxes reused.
> 
> ```nika
> pub struct Tag { n: i64 }
> impl Drop for Tag { fn drop(mut self) { println(f"end {self.n}") catch {} } }
> pub enum Tree { Leaf, Node(Tree, Tag) }
> pub fn inc(t: Tree) -> Tree {
>   return match t {
>     Tree::Leaf => Tree::Leaf,
>     Tree::Node(l, v) => Tree::Node(inc(l), Tag { n: v.n + 10 }),
>   }
> }
> pub fn made() -> Tree { return Tree::Node(Tree::Leaf, Tag { n: 1 }) }
> fn main() throws {
>   let t = made()
>   let u = inc(t)
>   println("made")
>   println(match u { Tree::Leaf => 0, Tree::Node(_, v) => v.n })
> }
> ```
> 
> 2. A struct tree cannot put a child back as it is, even with `keep`, so an ordinary tree insert cannot be written without a copy. It is refused with NK2106 ("`n` is only borrowed here"), while NK1334 says to remove the `keep`. The `enum` form of this works.
> 
> ```nika
> struct Node { value: i64, left: Node?, right: Node? }
> fn ins(keep t: Node?, k: i64) -> Node? {
>   return match t {
>     null => Node { value: k, left: null, right: null },
>     n => Node { value: n.value, left: ins(n.left, k), right: n.right },
>   }
> }
> ```
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
