# ADR-c-boundary-v2: A Call Into C Is Written Inside `unsafe`; What Crosses Is a View for the Call, an Opaque Handle Named `ref` or `mut`, Memory Handed Back With Its Length, or a Pointer of ADR-pointers-v1

**Status:** Accepted
**Date:** October 3, 2026 (D1-D8, D10-D14); November 21, 2026 (D9, owner's decision on #2486); December 20, 2026 (D7 changed, D15-D20, owner's decisions in the session that compared the boundary with Fil-C)
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decision was reached
**Answers:** how a program calls a C function: which words the boundary takes
and where it is visible; what a C signature with a pointer in it is written as
— a buffer the caller owns, a handle the library owns, text the library hands
back, memory the library hands back with its length; whether a call changes a
handle; and how a declaration says that C may hand back nothing, including
through an out-parameter
**Related:**
[ADR-298](adr-298.md) D1 and D8 (a reserved word is not a name, and a word is reserved only for a construct),
[ADR-276](adr-276.md) (a keyword is the most expensive thing a language adds; D20, a `throw` is an expression),
[ADR-277](adr-277.md) D7 and [ADR-288](adr-288.md) D21, D24 (what a body-less declaration says by default, and what `sync` promises),
[ADR-rust-boundary-1](adr-rust-boundary-1.md) D3 (a described Rust crate is fail-closed; the same boundary one language over),
[ADR-024](adr-024.md) D1 (`?`, the absence of a claim),
[ADR-views-v5](adr-views-v5.md) D1, D3 (a view is what the compiler writes; a parameter that changes says `mut`),
[ADR-179](adr-179.md) D1 and [ADR-184](adr-184.md) D1, D3, D4 (a run is a type everywhere, and a view is spelled `ref X`),
[ADR-152](adr-152.md) D1 (`Array[T, N]` carries its length),
[ADR-285](adr-285.md) D1 (a length is an `i64`),
[ADR-278](adr-278.md) and [ADR-279](adr-279.md) (`T?`, `??` and `?.`),
[ADR-297](adr-297.md) (`cleanup`),
[ADR-284](adr-284.md) (the other direction: letting C call in),
[ADR-324](adr-324.md) D6 (`extern` is written without a convention),
[ADR-pointers-v1](adr-pointers-v1.md) (the raw pointer D9 admits, and what the compiler checks about it),
[ADR-327](adr-327.md) D8, D17, D19 (where a list lives is known while building and followed; where it cannot be followed, the program writes `.clone()`),
[ADR-views-v5](adr-views-v5.md) D9 (a change in place while a view lives, `NK2305`),
[ADR-decision-records-v2](adr-decision-records-v2.md) D3 (this version states every decision; v1 is in the history),
Part I 2.1, 2.3, 6.4, 6.6; Part III 15.1, A.2, C.1

## 1. Question

**How does a Nikaia program call a C function, and what may a C signature say?**

Part III 15.1 writes C interoperability as an `extern` block and a call
inside `unsafe { … }`. That needs two reserved words with constructs, a rule
for what a body-less C declaration promises, and an answer to the question
every useful C signature raises: a pointer. Most of C is pointers — `libc`'s
memory surface and every library that hands out a handle (a database
connection, a file, a compressor) — and the one thing this language is built
not to allow is a pointer that outlives what it points at. Without an answer,
only C functions over plain numbers (`getpid`, `abs`) are writable. And C's
`NULL` — the `fopen` that cannot open, the `getenv` that finds nothing, the
out-parameter a constructor fills — needs a spelling, or a declaration lies
about what it hands back.

Two shapes are left once views, handles and text are answered. **A C function
hands back memory with a length**: `sqlite3_serialize` hands back bytes the
caller frees with `sqlite3_free`, `sqlite3_column_blob` hands back bytes the
statement owns until its next step. With only a raw pointer, every call site
writes `p[0..<n]` inside `unsafe` and states the length itself, where a
declaration could state it once. And **such memory lives as long as a handle
is not changed**, so a declaration has to say which calls change a handle.

## 2. How others do it

The boundary is compared with the language below, because that is what the
lowering is: Rust.

| Language | Its answer | What does not transfer |
| :--- | :--- | :--- |
| Rust | an `extern "C"` block of declarations, every call inside `unsafe`; a C pointer is `*const T` / `*mut T`, dereferenced inside `unsafe` | the unchecked pointer into the program's own values: in Rust the author sees every reference a pointer could break, here the compiler makes them, so a pointer into a value of this language is checked ([ADR-pointers-v1](adr-pointers-v1.md)) |
| Rust | `&[T]` is a fat pointer (address and length) | C has no such thing; a declaration that passed one would be a signature the two languages disagree about, and `rustc` would answer with `improper_ctypes` about a generated file (Part III C.1) |
| Rust | `Option<NonNull<T>>` lies over one machine word | carries over exactly, and is why a nullable handle costs nothing (D11) |
| Rust | memory C hands back becomes a slice by `slice::from_raw_parts(p, n)` at each call site, inside `unsafe`; a binding generator writes the raw signature only (from memory, not checked) | the length stated once per call site, by whoever calls: here the declaration states it once (D15) |
| Fil-C 0.688 | every pointer carries an invisible capability (its object's bounds, whether it is freed); every access is checked at run time; a garbage collector keeps freed memory from being reused while a pointer to it lives; nothing is refused while building (its README and `Manifesto.md`, read in its repository) | the checks run where the build could have known, and the collector and the whole-world rebuild are what this language is built without; what carries over is the idea that the bounds travel with the memory, which a declaration gives here while building (D15, D19) |
| Swift | `UnsafeBufferPointer(start:count:)` pairs an address with a count; the count is the caller's (from memory, not checked) | the pairing carries over; who states the count does not |

## 3. Options, weighed

| Option | Lost because |
| :--- | :--- |
| Reserve `extern` and `unsafe` ahead of their constructs | a word reserved with no construct buys only a sentence the undeclared-name refusal can say for free ([ADR-298](adr-298.md) D7, D8); reserved *with* the constructs, in one change, they carry their weight (D1) |
| Mark the boundary with an attribute on the declaration | the boundary would be visible in a file beside the call, not at the call a reader reads (D3) |
| An `extern` declaration may pause unless it says `sync`, as a function type does | C has no suspension point; a C function that sleeps **blocks** a thread, and calling that pausing would make every C call an `.await` of a future nobody produced (D2) |
| No raw pointer at all, `malloc` unwritable | every allocator, intrusive structure and address C keeps past its call would have to be written in Rust; the safe forms stay the first choice, and the pointer beside them is checked where it points into the program's values (D9) |
| A raw pointer as a C-boundary form only | a pointer into raw memory or into a program's value is not about C; it is its own topic, and the boundary only says how a pointer crosses (D9) |
| A constructor for a handle, so an out-parameter has something to point at | an address somebody chose is the one thing a handle may never be; a nullable slot is the answer (D10, D14) |
| Reserve `opaque`, `type`, `released`, `by` | the grammar is scannerless and the position says it; all four are names a program may want (D7) |
| A separate nullable spelling for handles | a second spelling for what `T?` already says (D10) |
| Trust a declaration without `?` | a handle that is secretly null is undefined behaviour in a non-null hull; one branch on a call already crossing into C is the price of the check (D12) |
| `CStr::to_string` fails on a null address | conflates *there is no text* with *the bytes are not text*, which a caller answers differently (D13) |
| `?` on a boundary view belongs to the view, as in Part I 2.3 | a view at the boundary lives for the call and is never absent, so that reading is a shape nothing writes, and the out-parameter is what every C library with one means (D14) |
| Rust crate calls in `unsafe` too | a different mechanism for a different guarantee: Rust's signature is checked through a description ([ADR-rust-boundary-1](adr-rust-boundary-1.md)), C's is asserted |
| Memory C hands back stays a raw pointer, cut with `p[0..<n]` at each call site | the length is stated at every call site instead of once, and every reader of the program checks it again (D15) |
| Bounds carried with every pointer and checked at run time, as Fil-C does | every access pays where the declaration could have said the length once; a pointer stops being one machine word (D11); C's own code is not rebuilt here, so its side stays unchecked anyway (D15) |
| Memory the caller owns is copied into a `Vec[T]` at the call | a copy on every call for memory that is already there; the copy is needed only where the compiler cannot follow the list, and there the program writes it (D16, D17) |
| Memory the caller owns is a type of its own that carries its release function | a third word in every such value, and a type every function taking a `Vec[T]` refuses; a list in a place of its own costs nothing where the compiler follows it (D16); the type stays a candidate for where it cannot (section 6) |
| A handle parameter without a word only reads the handle, as a parameter without `mut` does everywhere else | a forgotten `mut` on `sqlite3_step` lets a view outlive the step: memory freed under a view, silently (D20) |
| A handle parameter without a word changes the handle | the safe default, but a parameter without `mut` then means the opposite here of what it means everywhere else (D20) |
| The word only for a handle that some declaration hands back memory of | the rule would change after the fact: the first `of h` would make every other declaration of the handle wrong (D20) |

**The number that decided D1:** no program in `examples/`, no fixture in
`tests/` and nothing in the specification wrote `extern` or `unsafe` as a name,
and nothing was released, so reserving both broke nothing.

## 4. Decision

### D1 — `extern` and `unsafe` are reserved words, with their constructs.

They are on Part I 2.1's list because each has a construct — the `extern`
block, an item, and the `unsafe { … }` block, an expression — and a word is
reserved for a construct of this language and for nothing less
([ADR-298](adr-298.md) D8). `extern` is written without a convention: C's is
the only one on every target, and `extern "C"` is refused with `NK1227`
([ADR-324](adr-324.md) D6). Besides a call into C, `unsafe` holds what
[ADR-pointers-v1](adr-pointers-v1.md) puts inside it: every operation on a
pointer.

### D2 — An `extern` declaration is `sync` and cannot `throw`, without writing either word.

A body-less declaration in this language may pause unless it says `sync`
([ADR-277](adr-277.md) D7, [ADR-288](adr-288.md) D24). For a C declaration the
default is turned around: C has no suspension point, and a C function that
sleeps blocks a thread, which is the question `println` already answers
(Part II 12.1, [ADR-288](adr-288.md) D21), not a pause. `sync` is not written
because there is nothing it could be contrasted with. C has no failure channel
this language reads — a return value that means "it went wrong" is a value — so
the declaration carries no `throws`, which a body-less declaration carries
anyway.

### D3 — A call to an `extern` name is written inside `unsafe { … }`, and nowhere else.

That is what the word buys: the boundary is visible at the call, in the body a
reader reads. `unsafe` is an expression — a block with a value — and makes no
other rule: what is inside is checked as anything else is. A call to such a
name outside one is refused with `NK1143`, naming the block to write; the
refusal is this compiler's, not the language below's (Part III C.1). `unsafe`
stands on a block only — not on a function, an `impl` or a trait. The one other
thing written only inside it is an operation on a pointer
([ADR-pointers-v1](adr-pointers-v1.md) D2).

### D4 — What a C declaration does not say is fail-closed.

`touches` is *everything* and `locks` is *may*, as for a described crate
([ADR-rust-boundary-1](adr-rust-boundary-1.md) D3), and for a stronger reason: a C signature says less
than a Rust one. An argument type the language cannot name is `?`
([ADR-024](adr-024.md) D1), and a program may do with such a value what it may
do with any `?`.

### D5 — A buffer is a view, and it lives for the call.

```nika
extern {
    fn read(fd: i32, buf: ref mut Array[u8], count: usize) -> isize
    fn strlen(s: ref Array[u8]) -> usize
}
```

`ref T`, `ref mut T`, `ref Array[T]` and `ref mut Array[T]` in an `extern`
declaration are the pointer C wants, and each lives **for the call**, which is
what a view is everywhere in this language ([ADR-views-v5](adr-views-v5.md) D1, Part I
6.6). Nothing is stored and nothing escapes. A `ref Array[T]` takes whatever
lends a run of `T` — a `Vec[T]`, an `Array[T, N]`, and text where `T` is `u8` —
and the call makes the address; nothing fits *out* of a boundary view, because
what C hands back is an address and the value made of it is D7's handle or D8's
copy. In a declaration a `ref Array[T]` lowers to an address, not to Rust's fat
pointer. `ref mut` belongs to the boundary: away from it a parameter that may
change is written `mut name: T` ([ADR-views-v5](adr-views-v5.md) D3), and a `ref mut`
outside an `extern` declaration is refused with `NK1158`. A `ref` on a word (`ref i32`, `const int32_t *`) is likewise the boundary's alone: away from it it is `NK1257` ([ADR-views-v5](adr-views-v5.md) D4). A `ref Array[T]`
is a view of a run everywhere ([ADR-179](adr-179.md) D1); only in a declaration
does it become an address beside a count. The spelling is
[ADR-184](adr-184.md)'s.

### D6 — A length beside a view is checked at the call.

A `ref Array[T]` followed by a `usize` is one fact in C, and the declaration is
where this language says so. The **type** marks the length, not the parameter's
name: `usize` is not a type this language's own values have
([ADR-285](adr-285.md) D1), so a declaration that writes one beside a buffer is
saying C's `size_t`. A caller passes an `i64` and the conversion is emitted. A
call whose count cannot be shown to be at most the buffer's length is refused
with `NK1159`. Two shapes are accepted, narrow on purpose: the buffer's own
`len()`, and a constant a known length covers — an `Array[T, N]` carries its
length ([ADR-152](adr-152.md) D1), a `Vec[T]` does not; a zero is covered by
every buffer. Anything else is refused asking for one of the two.

### D7 — A handle is opaque, declared, and released by a `cleanup`.

```nika
extern {
    opaque type FILE released by fclose
    fn fopen(path: ref Array[u8], mode: ref Array[u8]) -> FILE
    fn fileno(ref f: FILE) -> i32
    fn fclose(f: FILE) -> i32
}
```

An **opaque type** is an address the language never dereferences. It is moved
and stored like any value; it has no fields, no indexing and no constructor —
there is no value of one this language can make, and an address somebody chose
is the one thing a handle may never be. A field, an index or a call reaching
past one is refused with `NK1160`. Its release is a `cleanup` the compiler runs
at the end of its scope (Part I 6.4), so a handle cannot be forgotten. A handle
is **lent** to every declaration but its release, `ref` or `mut` as D20 says:
`fileno(f)` reads it and `f` is still the caller's, while `fclose(f)` takes it and *is* the cleanup. A handle
is the address itself, so a handle passed by value is C's pointer and
`ref mut FILE` is `FILE **`. What the language cannot check is a C function
that keeps the address past its own call, and it says so. None of `opaque`,
`type`, `released` and `by` is reserved: each means something only in this
position.

### D8 — Text a C library hands back is a `CStr` handle that `std` copies.

A C string is memory the caller does not own, whose lifetime is the library's,
ending at a zero byte. It arrives as `foreign::CStr`, an opaque handle with
**no** cleanup, and `to_string` copies it into a `String` — the walk to the zero
byte is written once, inside `unsafe`, in `std`, and a program writes no
`unsafe` of its own for it. The copy fails in one way: where the bytes are not
UTF-8, which is what `fs::read_to_string` fails on. A string that is not there
is D13's.

### D9 — An address C may keep is a `raw::Pointer[T]`; the view and the handle stay the forms to reach for.

```nika
use std::raw

extern {
    opaque type FILE released by fclose
    fn fclose(f: FILE) -> i32
    fn malloc(size: usize) -> raw::PointerMut[u8]?
    fn free(p: raw::PointerMut[u8])
    fn setvbuf(mut f: FILE, buf: raw::PointerMut[u8]?, mode: i32, size: usize) -> i32
}
```

In an `extern` declaration, `raw::Pointer[T]` is C's `const T *` and
`raw::PointerMut[T]` is C's `T *` **that C may keep past its call**, which a
view of D5 never is. A `?` on one is C's `NULL`, in one machine word as for a
handle (D11). What the compiler checks about a pointer is
[ADR-pointers-v1](adr-pointers-v1.md)'s: a pointer into a place of the program
does not leave that place's scope (pointers-v1 D6), so the pointer C keeps comes
from raw memory or from C itself, and passing one into a place is refused as
leaving it. `malloc` is declared as any C function is; `raw::alloc` is the same
without a declaration (pointers-v1 D7).

D5 and D7 stay what a program writes first: a buffer lent for the call is a
view, and a thing a library owns is an opaque handle, and neither can dangle.
They were always a pointer's safe subset, so admitting the pointer took nothing
from them; it adds the shape they cannot say, an address that outlives the call.

### D10 — A handle that may be absent is a `T?`, and that is all.

```nika
extern {
    opaque type sqlite3 released by sqlite3_close
    fn sqlite3_open(path: ref Array[u8], db: ref mut sqlite3?) -> i32
    fn sqlite3_errmsg(ref db: sqlite3) -> foreign::CStr?
}
```

Part I 2.3's nullable on a handle means what it means everywhere: a type is
non-nullable unless it says otherwise, `??` and `?.` get past it, and `NK1217`
and `NK1125` are what a program that forgets meets. There is no second spelling
and no rule of its own.

### D11 — `null` is the address, so a nullable handle costs nothing.

A handle holds a **non-null** address and `T?` is the absence of one — the same
two states C spells with a pointer and `NULL`. A nullable handle is one machine
word, and `ref mut sqlite3?` is `sqlite3 **` exactly as C writes it, which is
what makes an out-parameter work rather than merely typecheck: a shape chosen
freely would be the right words around the wrong memory.

### D12 — A declaration that does not say `?` is a claim, and it is checked.

`fn fopen(…) -> FILE` says *this never hands back nothing*. Where C does, the
program aborts with a message naming the declaration (Part III A.2) — never a
handle that is secretly null. The claim is the author's and the check is the
compiler's, as with D2's `sync`: a declaration is written from a header by
somebody reading it, and reading is where it goes wrong; one branch on a call
already crossing into C is the cost.

### D13 — A `CStr` is nullable like any other handle.

`getenv` is declared `-> foreign::CStr?` and the program writes `??` or `?.`:
*there is no text* is a value, not a failure of `to_string`.

### D14 — At the boundary a `?` on a `ref mut T` or a `ref Array[T]` belongs to what it points at.

`ref mut sqlite3?` is a slot that holds a handle or nothing, not a view that may
be absent: a view at the boundary lives for the call (D5) and is never absent,
so the other reading is a shape nothing writes. This is the one place Part I
2.3's reading is turned around, and only for those two forms; a plain `ref T?`
stays 2.3's nullable view.

### D15 — Memory a C function hands back is declared with its length, and the compiler makes the run.

```nika
extern(library: "sqlite3") {
    opaque type sqlite3_stmt released by sqlite3_finalize
    fn sqlite3_finalize(stmt: sqlite3_stmt) -> i32
    fn sqlite3_step(mut stmt: sqlite3_stmt) -> i32
    fn sqlite3_column_bytes(ref stmt: sqlite3_stmt, column: i32) -> i32
    fn sqlite3_column_blob(mut stmt: sqlite3_stmt, column: i32) -> ref Array[u8]? of stmt
        len sqlite3_column_bytes(stmt, column)
}
```

A result that is memory with a length says where the length comes from, after
`len`. Four sources are accepted, narrow on purpose as D6's are:

* a **parameter** of the declaration that is a number (`len n`);
* an **out-parameter** of the declaration, a `ref mut` of a number, read after
  the call (`len size`);
* a **constant** (`len 16`);
* a **call of another declaration of the same block** whose arguments are
  parameters of this one, and whose every handle parameter is `ref` (D20)
  (`len sqlite3_column_bytes(stmt, column)`).

Anything else after `len` is refused with `NK1407`. The compiler writes what
the call becomes: it calls the declaration, then reads or calls for the length,
in that order (SQLite answers `sqlite3_column_bytes` for the conversion
`sqlite3_column_blob` made), and makes the run of that many elements. A length
below 0 ends the program with a message naming the declaration, as a broken
`?` claim does (D12); a null address is the `?`'s absence, or, where the
result says no `?`, D12's abort. The length counts elements of `T`, as an
`i64` ([ADR-285](adr-285.md) D1).

What the length promises is the declaration's claim, as D12's non-null is: the
compiler cannot see that C wrote that many elements. The claim stands **once**,
in the declaration, where it is checked against the library's documentation,
and not at every call site. **Memory C hands back unwritten** (`malloc`,
`sqlite3_malloc`) is not such a result: its elements are not values yet, and
it stays D9's pointer. `len`, `of` and `grown` are not reserved: each means
something only in this position, as `released` and `by` do (D7).

### D16 — Memory the caller owns from the call on is a `Vec[T]` in a place of its own.

```nika
extern(library: "sqlite3") {
    opaque type sqlite3 released by sqlite3_close
    fn sqlite3_close(db: sqlite3) -> i32
    fn sqlite3_free(p: raw::PointerMut[u8])
    fn sqlite3_serialize(ref db: sqlite3, schema: ref Array[u8], size: ref mut i64, flags: u32) -> Vec[u8]?
        released by sqlite3_free len size
}
```

A result `Vec[T]` with `released by f` and `len` is memory the caller owns from
the call on, which `f` gives back. It is a `Vec[T]` like any other, whose
**place** is that declaration's: a place as [ADR-327](adr-327.md) D19 has them
(`Outside`, `Block`, `Turn`), known while building, of no size, never kept in
the value. The compiler follows the list from the call as D8 and D17 of
ADR-327 follow a list: through locals, results, the parameters of functions
whose every call it sees, and the fields of values built in the package. Where
the list ends, `f` is called with its address. Its capacity is its length.

The element type is one that crosses the boundary by value: a number, `bool`, `scalar` or a
`pub extern struct` (Part III 15.1); another is refused with `NK1409`. A list
of text or of lists would read C's bytes as this language's values. `f` is a
declaration of the same block with one parameter that takes the address; a
`released by` naming anything else is `NK1408`, as is a `Vec[T]` result
without `released by` and `len`.

### D17 — Where the compiler cannot follow such a list, the program writes `.clone()`.

A list in a C library's place reaching where the compiler cannot follow it —
a parameter a `pub` function keeps, a value read out of a shared value, a
container whose elements come from several places — is refused with `NK2509`,
and the help names the `.clone()` to write. A parameter the function does not
keep only borrows the list ([ADR-views-v5](adr-views-v5.md) D1), which stays
the caller's, so it is handed on without a clone. The clone is a list in this language's
memory and goes on from there as any list does. A copy is written or refused,
never inserted, as ADR-327 D8 has it for a list handed to a Rust owner. How
far the compiler follows decides how often a `.clone()` is asked for, never
whether one is made unseen.

### D18 — Such a list grows only where its declaration says how.

`grown by g` after `released by f` names a declaration of the same block that
takes the address and a size in bytes and hands back the new address or null
(`sqlite3_realloc64`, `realloc`). A growing operation (`push`, `insert`,
`reserve`, `extend`) on a list in that place grows it through `g`. Without
`grown by`, the place is known while building, so a growing operation on such
a list is refused with `NK2510` while building, and the help names the
`.clone()` to write. A null from `g` is a full block, as a refused growth is
anywhere ([ADR-327](adr-327.md) D6).

### D19 — Memory a handle owns is a view of the handle, and ends when the handle is changed.

`-> ref Array[T]? of h` with `len` (D15) is memory the library keeps and lends
until the handle `h` changes: `sqlite3_column_blob`'s bytes until the
statement's next step. `h` names a handle parameter of the declaration. The
view lives as a view of `h` does (Part I 6.6): it ends at the next call that
takes `h` `mut` (D20), at `h`'s release and at `h`'s end, and a use after that
is refused with `NK2305`, as a use of a view after a change in place of what it
views is ([ADR-views-v5](adr-views-v5.md) D9). The message names the call that
changed the handle. `of` naming no handle parameter, `of` on a result that is
not a `ref Array[T]`, and a `ref Array[T]` result without `of` or without
`len` are refused with `NK1408`.

The view hangs on the handle **as a whole**. A library that changes only a
part of what a handle holds (SQLite converts one column) still ends every view
of the handle at that call; that is the narrow start, and a finer one is not
decided here (section 6).

### D20 — Every handle parameter of an `extern` declaration says `ref` or `mut`.

```nika
fn sqlite3_step(mut stmt: sqlite3_stmt) -> i32
fn sqlite3_column_type(ref stmt: sqlite3_stmt, column: i32) -> i32
```

`ref h` says the call only reads the handle; `mut h` says it changes it. A
handle parameter, `T` or `T?` of an opaque type, of a declaration that is not
the handle's release says one of the two, and one that says neither is refused
with `NK1405`. The release takes the handle and is written without a word; a
word there is `NK1405` too. `ref` before a parameter's name anywhere else
(except `ref self`) is `NK1406`. A `ref mut T?` out-parameter (D14) is a slot,
not a handle parameter, and takes no word. The call lends the handle either way
(D7); only a `mut` call ends the views of D19. A `mut` call is a `mut` hand-over
of the handle, as for any parameter that says `mut`: the caller's binding is
`let mut`, or the call is refused with `NK1139`, as it is already.

Whether a C function changes what a handle holds is in C's code, which the
compiler does not see, so the word is the declaration's claim, as `?` is (D12).
That is why neither reading is a default: without a word, a forgotten `mut`
would let a view outlive the change, and a forgotten `ref` would refuse a
correct program. With the word required, nothing can be forgotten, only
written wrong, at one place a reader can check against the library's
documentation. The rule holds for every handle, whether or not a declaration
hands back memory of it, so it does not change when the first one does.

## 5. Consequences

* A program calls C as Part III 15.1 writes it: `extern { fn strlen(s: ref
  Array[u8]) -> usize }` and `unsafe { strlen(text) }`. The C libraries worth
  calling are writable, because a buffer and a handle are what their surfaces
  are made of, and most of C's handle-returning surface — `fopen`, `getenv`,
  `dlopen`, `sqlite3_errmsg` — says honestly that it may hand back nothing.
* Through a view or a handle, a dangling dereference is impossible by
  construction rather than by review: a view lives for the call and a handle is
  never dereferenced. A raw pointer (D9) is the one boundary form that can
  dangle, and it is written only inside `unsafe`.
* The boundary is described in this language's own words — a view, a
  `cleanup`, a `T?` — as [ADR-284](adr-284.md) describes the other direction.
* A `T?` reaches a parameter that takes a `T` through `?? throw`:
  `slot ?? throw Refused::NoDatabase` is a `sqlite3`
  ([ADR-276](adr-276.md) D20 meeting [ADR-279](adr-279.md)'s `??`).
* Memory a library hands back with a length is a run the compiler made from a
  length stated once (D15): `sqlite3_column_blob` and `sqlite3_serialize` are
  read without `unsafe` past the call and without `p[0..<n]` at the call site.
  Memory the caller owns is a `Vec[T]` without a copy (D16); a copy is written
  where the compiler loses the list (D17) or where it would grow (D18).
* A view of memory a handle owns cannot be used after the handle changed
  (D19); what was a dangling pointer the program had to avoid by reading the
  library's documentation at each call is a refusal while building.
* **Every existing declaration that takes a handle changes** (D20): it gains
  `ref` or `mut`. In this repository that is `examples/sqlite`, the boundary's
  tests and the snippets of the Rust tests that build C declarations; the
  refusal is staged so that each is moved before it holds.
* **What it costs:** two reserved words; two declaration forms (the view and
  the opaque type); the length check, whose narrowness means a `usize` beside a
  buffer that is *not* its length (an offset) cannot be declared; a handle's
  cleanup; the check behind every handle a declaration claims is never null; and
  one `std` function for C strings; the `len`, `of`, `released by` and `grown by`
  clauses on a result and the glue the compiler writes for them; a place per
  declaration that hands back owned memory; a word on every handle parameter;
  seven refusals (`NK1405`-`NK1409`, `NK2509`, `NK2510`) and one reused
  (`NK2305`).

## 6. What this does not decide

* **`unsafe` on anything but a block.**
* **A callback into Nikaia** passed to a C function, which wants the
  function-type lowering of [ADR-277](adr-277.md).
* **A null a C function writes into a buffer**, which is the caller's memory
  rather than a handle.
* **Whether a handle may be compared to `null`.** `??` and `?.` are how a `T?`
  is read; `x == null` on a handle does not compile, because a handle does not
  compare; whether it may is not decided here.
* **An out-parameter of anything but a handle.** `ref mut i32` is D5's already;
  what a `ref mut Vec[i64]` at the boundary would mean no program has asked.
* **A length computed from several values** (`(nrow + 1) * ncol` for
  `sqlite3_get_table`) and **a length in a field of an `extern` struct**
  (`sqlite3_index_info.aConstraint` beside `nConstraint`, `iovec`): both are
  wanted, each its own decision after D15's sources are built.
* **A view of a part of a handle** (`of stmt[column]`), so that a call
  changing one column ends only that column's views (D19).
* **Whether `of h` holds for a `CStr`**, and whether a `CStr` from a
  declaration that takes a handle must say it: today a `CStr` is not checked
  for how long it lives (D8), so one read after the statement's next step
  reads freed memory.
* **A list in a C library's place where the compiler cannot follow it, without
  a copy**: the runtime knowing such lists by their address, as it knows a
  block's (ADR-327 D19), or a type that carries its release function (section
  3). D17's `.clone()` is the start.
* **Memory C keeps of the caller's** (`sqlite3_bind_blob` with
  `SQLITE_STATIC`) stays D9's pointer.
