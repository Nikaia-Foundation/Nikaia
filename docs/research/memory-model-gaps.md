# Where Nikaia's memory model falls short of Perceus/Koka, Lean 4, Swift and Rust

Lane memory-gaps, 2026-12-23, at `develop` 094492322. A study, not a
decision: it records what the others do, what Nikaia does today, and where
the difference is a gap. Every Nikaia cell rests on a source line or on a
probe below (compiler `target/fast/nikaia`, `nikaia run` for the output,
`nikaia lower FILE` for the Rust it writes). Figures are quoted from the
issues that measured them; this lane ran no benchmark (the measurements are
lane memory-bench's).

Sources of the others:

* **Perceus**: Reinking, Xie, de Moura, Leijen, *Perceus: Garbage Free
  Reference Counting with Reuse* (PLDI 2021, MSR-TR-2020-42): §2.3 drop
  specialization, §2.4 reuse analysis, §2.5 reuse specialization, §3.3
  borrowing, Theorem 4 (garbage free). Koka source `src/Backend/C/Parc.hs`
  (`specializeDrop`, borrow `ParamInfo`), `ParcReuse.hs` (the reuse token and
  its run-time `is-unique` test), `ParcReuseSpec.hs`.
* **Frame-limited reuse**: Lorenzen, Leijen, *Reference Counting with
  Frame Limited Reuse* (ICFP 2022, MSR-TR-2021-30) §3.2, §4.2.
* **TRMC**: Leijen, Lorenzen, *Tail Recursion Modulo Context* (POPL 2023,
  MSR-TR-2022-18) §5, §5.2.
* **FBIP / `fip`**: Lorenzen, Leijen, Swierstra, *FP²: Fully in-Place
  Functional Programming* (ICFP 2023, MSR-TR-2023-19) §1-2: the `fip`
  keyword is a static check that a function runs in place with no allocation.
* **Lean 4**: `src/include/lean/lean.h` (`lean_is_exclusive`, the sign of
  `m_rc` marking an object shared between threads, `lean_array_set_core`);
  Ullrich, de Moura, *Counting Immutable Beans* (IFL 2019, arXiv 1908.05647):
  reset/reuse and the borrow inference that marks a parameter owned when it
  is reset or passed on owned.
* **Swift**: ARC with copy on write for `Array`/`String`
  (`isKnownUniquelyReferenced`), OSSA (`docs/SIL/OwnershipSSA.md`),
  `consuming`/`borrowing` parameters (SE-0377), `@_eagerMove`.
* **Rust**: `library/alloc/src/vec/in_place_collect.rs` (a
  `vec.into_iter().map(..).collect()` writes into the source buffer when
  alignment and size fit), `Box` moves, no tail-call or TRMC guarantee.

## The table

| technique | Perceus/Koka | Lean 4 | Swift | Rust | Nikaia |
|---|---|---|---|---|---|
| Who decides that a value is unique | run time: `is-unique` on the count (ParcReuse.hs) | run time: `lean_is_exclusive` | run time: `isKnownUniquelyReferenced` in CoW | compile time: ownership | **built**, compile time: no count at all, Rc/Arc only by proof (spec Part I 6, `10-nikaia-light.md:2849-2875`; P1, P5 lower without a count) |
| Reuse token / reset-reuse of a node | built (§2.4) | built (reset/reuse) | no | by hand (`Box` reused in a `match` on an owned value) | **missing**: P1, P1b allocate every node new (gap 1, #577) |
| Drop specialization | built (§2.3) | partly (`lean_dec_ref` per field) | no | `Drop` per type, recursive | **partial**: drop is Rust's, recursive; a list of 200 000 cells overflows on drop alone (P3b, gap 5, #4595) |
| Borrow inference for parameters | built, by heuristic (Parc.hs `ParamInfo`) | built, by heuristic (owned when reset/reused) | `borrowing`/`consuming` by hand, inferred for some | written by hand (`&`, `T`) | **built**: inferred, with a tethered result (P4); but never chooses owned for reuse, and overrides a written `keep` (P1b, P2b, gap 2, #4760) |
| FBIP check (`fip`) | built (FP²) | no | no | the borrow checker proves no copy, not no allocation | **missing, no decision** (gap 4, #4762) |
| TRMC / destination passing | built (POPL 2023) | no (tail calls only) | no | no | **missing, no decision**: P3c is plain recursion behind a constructor (gap 3, #4761) |
| In-place update of a unique array | built (`is-unique` then write) | built (`lean_array_set_core` when exclusive) | CoW: copies when shared | built (`&mut`) | **built**, statically: P5 moves the list and writes in place |
| In-place map/collect of a list at its last use | built (reuse of the vector when unique) | built (`Array.map` in place when exclusive) | CoW: in place when unique | built (`in_place_collect.rs`) | **missing**: P2, P2b write a fresh buffer (gap 2, #4760) |
| Frame-limited, space-safe reuse | built (ICFP 2022) | no bound | n/a | drop at last use | **partial**: a value dies at its last use, but a block region keeps a dead tree's nodes until the block ends (P1, gap 6) |
| Region allocation for trees | no (malloc per cell, mimalloc) | no (small-object allocator) | no | crates (bumpalo) | **built**: task-block regions (ADR-327 D12/D19); binary-trees d14 446.8 M instructions vs Rust `Box` + glibc 812.5 M (`docs/decision-2383-memory.md`) |
| Consuming forms of library operations | reuse makes them free | reuse | `consuming` | by hand (`into_*`) | **built**: consuming twins (`adr-text-representation-v2.md` D42, D43) and a view giving its buffer (D32) |
| Copies the compiler inserts | dup/drop inserted, counted | inc/dec inserted | retain/release inserted | none | **built**: none; an indistinguishable copy is left out and warned (`adr-views-v5.md` D35) |

## Where Nikaia leads

* **No count, no test.** Koka, Lean and Swift decide uniqueness at run time:
  every reuse costs a load and a branch on the count, and every shared value
  pays an increment and a decrement. Nikaia decides it in the checker; P1 and
  P5 lower to plain Rust values and moves, with no `Rc` and no count.
  Lean must additionally mark an object shared between threads (negative
  `m_rc`) and then may never reuse it; Nikaia chooses `Arc` only where a proof
  needs it (spec Part I 6, `10-nikaia-light.md:2849-2875`).
* **Regions.** A task block allocates a tree's nodes in one region and frees
  them at once (ADR-327 D12/D19). binary-trees d14: Nikaia 446.8 M
  instructions, Rust `Box` + glibc 812.5 M, Rust + mimalloc 432.1 M
  (`docs/decision-2383-memory.md`).
* **Borrow inference with a result's source.** P4: `fn total(xs: &[i64])`
  and `fn keeps(xs: &[i64]) -> &[i64] { xs }`; the caller writes nothing
  (`adr-views-v5.md` D1, D8). Koka's and Lean's inference only borrows
  parameters, never results.
* **In-place update without a test.** P5: the list is moved into the
  function and written in place; Lean and Koka write in place only after
  `is-exclusive` succeeds and copy otherwise.
* **Consuming twins and buffer giving** (`adr-text-representation-v2.md`
  D32, D42): pidigits at 2000 digits, twins −12.5 %, twins + reserve −26.8 %,
  an automatic Perceus-like reuse only −2.6 % on top (Spike: reusing a dead
  value's memory (#2795)).

## Where the others lead: the gaps

### Gap 1. A tree rebuilt by value allocates every node new (reset/reuse)

Koka (Perceus §2.4) and Lean (reset/reuse) turn `match t { Node(l, v, r) =>
Node(f(l), v + 1, f(r)) }` into a write into the matched node when it is
unique. Nikaia's open note #577 asks for this and holds it back until a
measurement; ADR-094 §4 (`docs/history/adr/adr-094.md:206-208`) leaves it to
the lowering, "measured before it is built". The spike #2795 estimated the
box reuse on a tree rewrite at about 61 % of the instructions.

P1b (`keep` written so that the parameter could be consumed):

```nika
enum Tree { Leaf, Node(Tree, i64, Tree), }

fn build(d: i64) -> Tree {
	if d == 0 { return Tree::Leaf }
	return Tree::Node(build(d - 1), d, build(d - 1))
}

fn inc(keep t: Tree) -> Tree {
	return match t {
		Tree::Leaf => Tree::Leaf,
		Tree::Node(l, v, r) => Tree::Node(inc(l), v + 1, inc(r)),
	}
}

fn count(t: Tree) -> i64 {
	return match t { Tree::Leaf => 0, Tree::Node(l, v, r) => count(l) + v + count(r), }
}

fn main() throws {
	let t = build(16)
	let u = inc(t)
	println(count(u))
}
```

`nikaia run p1b_keep.nika` prints the warning
`NK1334: `t` is marked `keep`, but `inc` never keeps it` and `196589`.
`nikaia lower p1b_keep.nika` writes:

```rust
fn inc(t: &Tree) -> Tree { nikaia_std::block::here(move |__here| inc__here(t, __here)) }
fn inc__here(t: &Tree, __here: &nikaia_std::block::Block) -> Tree {
    match t {
        Tree::Leaf => Tree::Leaf,
        Tree::Node(l, v, r) => { let l = nikaia_std::boxed::open(l); let r = nikaia_std::boxed::open(r); let v = *v; Tree::Node(nikaia_std::block::Boxed::placed_in(inc__here(l, __here), __here), v + 1, nikaia_std::block::Boxed::placed_in(inc__here(r, __here), __here)) },
    }
}
```

and in `main` `let u = inc(&t);`, although `t` is dead after the call. Every
node of `u` is a new allocation in the block; the 2^16 nodes of `t` stay
until the block ends. Same without `keep` (P1). The difference from Koka is
not the run-time test: Nikaia knows statically that `t` is unique and dead,
which is the better position, but does not use it.

Filed as a comment on #577 (the lowering above; its "not for `Vec`"
assumption does not hold, see gap 2).

### Gap 2. The parameter choice never picks owned for reuse; a list mapped at its last use gets a fresh buffer

Lean's borrow inference (arXiv 1908.05647) marks a parameter *owned*
when the body resets it or passes it on owned, so that the caller's last use
hands the memory over. Nikaia's inference (P4) only lends or keeps
(`adr-views-v5.md` D2: "a plain parameter is lent"), and the keep check
(`crates/nikaia-compiler/src/check_keep_marks.nika:3-9`) holds a written
`keep` against the inferred keeps: a `keep` that is never stored is the
warning NK1334 and still lowers as a borrow. There is thus no way, automatic
or written, to give a function its argument's memory to reuse.

The visible case is a list. Rust reuses the source buffer for
`xs.into_iter().map(f).collect()` (`in_place_collect.rs`); Lean and Koka
write `Array.map` into an exclusive array. #577 excludes `Vec` because
"Rust's `into_iter().map().collect()` already reuses", but Nikaia never
lowers to `into_iter` here.

P2b:

```nika
fn bumped(keep xs: Vec[i64]) -> Vec[i64] {
	let mut out: Vec[i64] = []
	for x in xs { out.push(x + 1) }
	return out
}

fn main() throws {
	let mut xs: Vec[i64] = []
	for i in 0..<1000 { xs.push(i) }
	let ys = bumped(xs)
	println(ys[999])
}
```

`nikaia run` prints NK1334 and `1000`; `nikaia lower` writes

```rust
fn bumped(xs: &[i64]) -> Vec<i64> {
    let mut out: Vec<i64> = vec![];
    out.reserve(xs.iter().size_hint().0); for x in xs.iter() {
        let x = *x;
        out.push(x + 1);
    }
    out
}
```

and the call `let ys = bumped(&xs);`, `xs` dead after it. P2
(`xs.iter().map(fn(x) { x + 1 }).collect()`, no `keep`) lowers to
`fn bumped(xs: &[i64])` with `List::with_capacity(size_hint)` and a push per
element: a second buffer of the same size. D34 (`adr-views-v5.md:722`) takes
the elements of an *owned local* at its last use, but a parameter is lent,
so the loop never owns `xs`.

This is where the static choice loses to Lean's: Lean picks owned by a
heuristic and pays a test; Nikaia's rule picks lent always and pays the
allocation. Filed as #4760 (`decision`): may the inference make a
parameter owned when its body reuses it, or does a written word say so.

### Gap 3. Recursion behind a constructor is not tail recursive (TRMC)

Koka turns `Cons(f(x), map(xs))` into a loop that writes the hole of the
last cell (TRMC, §5; destination passing, §5.2); a `map` over a million
cells then needs constant stack. Neither the specification nor an ADR
mentions tail calls, TRMC or destination passing (`grep -rn
"tail call\|TRMC\|destination" docs/specification` finds nothing): no
decision yet.

P3c:

```nika
struct Cell { value: i64, next: Cell? }

fn up(c: Cell?) -> Cell? {
	if c == null { return null }
	let x = c ?? Cell { value: 0, next: null }
	return Cell { value: x.value + 1, next: up(x.next) }
}

fn main() throws {
	let mut head: Cell? = null
	for i in 0..<20000 { head = Cell { value: i, next: head } }
	let h = up(head)
	println(h?.value ?? -1)
}
```

prints `20000` (20 000 cells); `nikaia lower` writes

```rust
fn up(c: Option<&Cell>) -> Option<Cell> {
    if c.is_none() { return None; }
    let mut __nikaia_slot_0 = None; let x = match c { Some(__nikaia_value) => __nikaia_value, None => &*__nikaia_slot_0.insert(Cell { value: 0, next: nikaia_std::block::Boxed::new(None) }) };
    Some(Cell { value: x.value + 1, next: nikaia_std::block::Boxed::new(up((*x.next).as_ref())) })
}
```

one Rust frame per cell. With 200 000 cells (P3) the run aborts with a
stack overflow, but P3b shows that building and dropping the list alone
already overflows there (gap 5), so the depth at which `up` itself fails is
hidden behind the drop. Filed as #4761 (`decision`, with a decision paper).

### Gap 4. No static check that a function runs in place (FBIP / `fip`)

FP² (§1-2) lets a Koka function say `fip`; the compiler then refuses it if
any path allocates or frees, given unique arguments. Nikaia has no such
mark and no decision; it would rest on gap 1 (without node reuse no
recursive rebuild could pass). Nikaia is in a better position than Koka for
it: uniqueness is already static, so the check needs no "assume unique"
premise. Filed as #4762 (`decision`), after #577.

### Gap 5. Drop is recursive

Perceus specializes the drop of a matched value (§2.3) and frees cell by
cell from a loop in the runtime; Rust's derived drop of a `Box` chain
recurses. Nikaia lowers to the derived drop.

P3b:

```nika
struct Cell { value: i64, next: Cell? }

fn main() throws {
	let mut head: Cell? = null
	for i in 0..<200000 { head = Cell { value: i, next: head } }
	println(head?.value ?? -1)
}
```

`nikaia run p3b_drop_only.nika` ends with
`thread 'main' has overflowed its stack`, exit 134; nothing but the drop
of `head` runs deep. Already the open decision "Dropping, cloning or
comparing a long list of a recursive type overflows the stack" (#4595);
added there as a comment with this probe (no new issue).

### Gap 6. A region keeps dead nodes until the block ends

Frame-limited reuse (ICFP 2022, §3.2) guarantees that reuse never keeps
more memory alive than the program could free. Nikaia's task-block regions
free at the block's end, not at the last use: in P1 the old tree `t` is
dead after `inc(&t)`, but its nodes sit in `main`'s block until the
program ends, so the peak holds both trees (2 × 2^16 nodes). With gap 1
built the old nodes would be the new ones; without it, the region doubles
the peak of every rebuild. Not filed separately: it is the space half of
#577 and is added to the comment there.

## Where the static decision loses

Perceus and Lean test uniqueness at run time, so they reuse whenever the
value happens to be unique, including on a path where the program might
have shared it. Nikaia decides once for all paths: a value that is shared
on any path is borrowed, and where it is borrowed the callee must allocate
(gap 2). The other side: a value that is never shared costs Nikaia nothing,
while Koka pays a `dup`/`drop` and a test per reuse. Building gaps 1 and 2
keeps that advantage; only a value shared on some paths stays on the
allocation, and that case is the one where Koka pays a test on every path.

## Not covered here

* The compiler's own allocations: The compiler allocates less (#2382,
  closed).
* A list dropped and built again in the same loop turn: #3297 (closed,
  blocked); gap 2 is the parameter case of the same reuse.
* The snake-case warning on the lowered `make__here` seen in P1: #4640.
