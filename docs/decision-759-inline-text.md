# Decision basis: text the compiler proves short (#759)

A note for the owner's decision on *Text the compiler proves short: an inline
representation chosen at compile time (#759)*. Nothing here is decided; the
draft ADR at the end is `Proposed`. Measured facts are marked **measured**,
everything else **not measured** or *from memory* (no web was used).

## 1. The feature, from zero

A program keeps a thousand short labels:

```nika
fn main() throws {
	let mut labels: Vec[String] = []
	for i in 0..<1000 {
		labels.push(f"#{i}")
	}
	println(f"{labels.len()} labels, the last {labels[999]}")
}
```

(Checked and run with `scripts/probe.nika`, 2026-12-27: prints
`1000 labels, the last #999`.)

Every label is text of its own, so today each `f"#{i}"` is a heap `Text`
of three words (length, pointer, capacity) plus a buffer in the task's block.
Yet the compiler knows that no label can be longer than 21 bytes: one byte
of literal and an `i64`, which is at most 20 bytes as text. The question
of this issue is whether such a value may be stored **inline**, as its
length and its bytes in the value itself, with no buffer and no pointer,
chosen by the compiler and never visible in the program. That would differ from C++'s small-string optimisation,
which checks the length at run time on every access, and it would add a fourth thing to
ADR-text-representation-v2's choice between a view, text of its own, and
`EitherText`.

## 2. Where the question comes from

The owner asked whether text can be stored inline wherever the compiler proves
its maximum length (issue body of #759). Nothing was waiting on it then. On
2026-12-23 the wordfreq measurement (§5.4) showed an allocation per word in
Nikaia against 50,028 in tuned Rust, and on 2026-12-27 the issue went back on
the decision list, with the Nikaia measurements to be taken after
*An f-string's text is not sized ahead, so every f-string with a hole grows
once (a realloc per label) (#4772)* lands. Three related ideas came up with it
(§7): reserving room after an f-string's literal start, building text on the
stack first and allocating once more is known, and storing short text inline
instead of behind a pointer.

## 3. What is already decided

| Record | What it says that matters here |
| :--- | :--- |
| [ADR-text-representation-v2](specification/adr/adr-text-representation-v2.md) D1-D2 | One text type, `String`; what lies below is the compiler's, per position; a `String` is a view wherever a view suffices. |
| same, D5 / D11 | A parameter the callee only reads is a `&str` below, whatever flows in. |
| same, D7-D8 | A copy is only an explicit `.clone()`; `.to_string()` on text is refused, so every `.to_string()` is on a non-text value. |
| same, D12-D15 | Every declared `String` / `String?` is a position; three tiers by what flows in (own → `String`, views only → `ref String`, both → `EitherText`, one branch on a read). |
| same, D16 | A list going in whole is linked to where it goes, not converted. |
| same, D22-D24 | Published positions take and give what their package puts in; `EitherText` is in `nikaia_std`. |
| same, D29 | A position only literals fill is a view of static text. |
| same, §3 option A | **Rejected:** every `String` a three-state handle. Every text value would pay a word and a branch, plus a conversion at every edge to `std`. |
| same, §6 | Leaves "a three-state representation of text" open, as far as the tether reaches. |
| [ADR-320](specification/adr/adr-320.md) | Text is UTF-8; **there is no `char`**, so the issue's "a `char` is at most 4 bytes" has no type to come from. D12 (word reads on `Bytes`, checked like a cut) is the model for the issue's case 4. |
| [ADR-327](specification/adr/adr-327.md) D12 | A task's text lives in its block: 16 pages of 4 KiB with a bump pointer per page; −38.5 % instructions against `malloc` on short tasks (its measurement). Every task has a memory budget. |
| [ADR-258](specification/adr/adr-258.md) | The four weights the options are judged by (§6, draft §3). |

## 4. Facts

**F1. Today's lowering (measured: `target/fast/nikaia lower` on a probe,
2026-12-27; the lowered file is in the appendix).**

| Nikaia | Rust below |
| :--- | :--- |
| `xs.push(i.to_string())` | `xs.push_in(nikaia_std::block::Text::from(i.to_string()), nikaia_std::block::place::Block)`: Rust's `to_string` allocates, `Text::from` takes the buffer over without a copy |
| `f"{c}{b}"` | `nikaia_std::block::format!("{}{}", c, b)` |
| `f"k{xs.len()}"` | `format!("k{}", xs.len() as i64)` |
| `m.insert(t, 1)` | `m.insert_in(t, 1, nikaia_std::block::place::Block)` |
| `println(f"…")` | `nikaia_std::io::println(format_args!(…))`: no text is built at all |

`Text` is three words over `PlacedVec` (`crates/unsafe/task-block/src/text.rs`).
Its `format` (line 1033) grows piece by piece with no size hint; that is
*An f-string's text is not sized ahead (#4772)*. A lookup in a map takes the
key as `nikaia_std::index::as_text(&k)`, a `&str`.

**F2. Where owned text with a bounded length is made (measured by grep,
`*.nika`, `--exclude-dir=target`, 2026-12-27).**

| | files | `.to_string()` | f-strings | with a hole | printed | stored |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `tools/` | 19 | 0 | 670 | 601 | 52 | 197 |
| `examples/` | 23 | 1 | 79 | 77 | 63 | 4 |
| `benches/` | 63 | 0 | 950 | 934 | 183 | 237 |

How it was counted (`grep -rhoP`):
- *f-strings*: `(?<![\w"])f"`.
- *with a hole*: `(?<![\w"])f"[^"]*\{`. This is approximate: a hole holding a string literal ends the match early.
- *printed*: `\b(e?print(ln)?|write(ln)?)\(f"`. These are lowered to `format_args!` and allocate nothing.
- *stored*: `(=\s*|\.push\(|\.insert\(|\.entry\(|return\s+)f"`, an f-string that becomes a value.

The one `.to_string()` is `examples/sqlite/src/main.nika:81`, and it is printed, not kept. `format(` occurs nowhere.

Grep cannot read a hole's type. An eyeballed sample of about 150 stored
f-strings in `benches/` found about 15 (≈ 10 %) whose holes are all integers.
Some examples are `f"{tenths / 10}.{tenths % 10}"`, `f"{n}"` and
`f"{instructions} | {mispredicted}"`, and most of them are in setup or report code, not in a hot loop.
The other holes are paths, names or other text, so they have no bound. **Not measured:** a count by
the compiler, which knows each hole's type.

**F3. Bounded grammar tokens make no kept text (checked by reading).**
`digit{3}` in `examples/access-log` and `digit{1,2}` in `examples/1brc.nika`
are parsed into integers (`dec[i32]`), so no text of them is kept. 1brc's
station name is a `ref Bytes` view, up to 100 bytes. The issue's case 2 has
**no occurrence** in our code.

**F4. Bounded kept cuts: one grep hit, not text**
(`benches/map/reference.nika:124`, `[0..<buckets + 16]` on a list). The issue's case 4 has
no occurrence either.

**F5. Bounds that come from the type** (*from memory*: Rust's `Display`, which
`format!` uses below; not checked in Nikaia's own formatting):
- `i8` 4, `u8` 3, `i16` 6, `u16` 5, `i32` 11, `u32` 10, `i64` 20, `u64` 20 bytes;
- `bool` 5;
- a literal is its own length.

An `f64` has **no small bound**: Rust's `Display` writes `1e300` out in
full, with 301 digits. An f-string's bound is the sum of its literal pieces and
its holes' bounds, so `f"w{n}"` with `n: u64` is at most 21 bytes.

**F6. Size.** `Text` is 24 bytes. An inline form of one length byte and 23
bytes is also 24 bytes, so for every bound up to 23 bytes, inline is
**never larger** than today's value, and it has no buffer behind it.
An f-string with one `i64` hole and up to three literal bytes fits in 23
bytes; one with two `i64` holes (up to 40 bytes) does not.

**F7. The examples of this paper are checked** with
`scripts/probe.nika -- --check --file` and run (2026-12-27; the files are in the appendix).

**F8. Not measured anywhere:** how much of the heap cost in §5, measured
against glibc `malloc`, remains against Nikaia's block (ADR-327 D12 claims
−38.5 % for short tasks, so the Rust numbers below **overstate** what Nikaia
would save).

## 5. Measurements

Hand-written Rust, `rustc` 1.100.1, built with:
- `--edition 2024`
- `-C opt-level=3 -C codegen-units=1 -C target-cpu=x86-64-v3`
- `-C target-feature=+crt-static`
- no LTO

They were counted with `valgrind --tool=callgrind --branch-sim=yes` (valgrind 3.22.0).
Allocations were counted by a counting `GlobalAlloc` in each program. Inputs come
from a fixed splitmix64 seed. **Within each group every variant printed the same
line** (the md5 of the stdout files matches). Ir is instructions, Bc
conditional branches and Bcm their mispredictions. All are **measured**,
2026-12-27.

### 5.1 (a) One million `i64` turned to text and kept in a `Vec`

The values are `(r as i64) >> (r & 63)`, so they have every length from 1 to 20.
Each run prints `1000000 texts, 10076341 bytes, check 198288617e6fe456`.

| variant | element | Ir | Bc | Bcm | allocations | peak live |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| heap, `v.to_string()` (today's lowering, F1) | 24 B | 525,408,582 | 81,764,734 | 4,923,625 | 1,000,006 | 43.5 MB |
| heap, sized exactly (own digit writer + `String::from`) | 24 B | 601,889,155 | 86,784,246 | 5,270,256 | 1,000,006 | 34.1 MB |
| **inline**, `[u8; 20]` + length (compile-time choice) | 21 B | **272,194,307** | 25,308,647 | 3,935,951 | **6** | 21.0 MB |
| common, inline ≤ 22 else `Box<str>` (run-time choice) | 24 B | 333,853,232 | 34,796,457 | 4,508,539 | 6 | 24.0 MB |

- Inline costs **−48 %** of the heap form's instructions, one million fewer
  allocations, and half the memory.
- Of the heap form's 525 M, `malloc`/`free` take about 288 M.
- The run-time common form costs **+23 %** over inline (one branch on every
  read and the tag), and is still −36 % against the heap.
- The *sized exactly* row is slower than `to_string` because my digit writer
  is slower than std's, not because of the representation.

### 5.2 (b) A `HashMap` with short owned keys (≤ 16 bytes)

The keys are `"k"` + a number below 50,000, the same key set as wordfreq. There
are one million counts (insert phase), then one million lookups over twice that
range, so half of them miss. Each run prints
`50000 keys, most 42, 288890 bytes, found 10007276, check 0ebbd8deb674c870`.

| variant | Ir | Bc | Bcm | allocations |
| :--- | ---: | ---: | ---: | ---: |
| heap key built per operation (`entry(String)`, owned probe): today's shape | 1,008,727,797 | 115,820,339 | 1,790,976 | 2,000,020 |
| **heap, looked up by a stack-built `&str`; copied only on insert** (option F) | **719,305,047** | 61,514,188 | 2,004,739 | **50,020** |
| inline 16-byte key, `entry(Inline)`, inline probe | 754,094,752 | 70,020,278 | 1,868,290 | 20 |
| inline key, looked up by `&str` | 712,921,887 | 60,245,768 | 1,789,220 | 20 |
| common (run-time) key, `entry`, common probe | 846,691,129 | 83,731,547 | 2,997,663 | 20 |
| common key, looked up by `&str` | 715,149,898 | 62,318,410 | 1,884,664 | 20 |

- Most of the gain comes from **not building an owned key for a lookup**.
  Option F alone is −29 % and leaves 50,020 allocations.
- Inline keys on top of F gain only **−0.9 %**.
- The run-time common form is +12 % over inline with owned probes, and costs
  nothing measurable with view probes.
- The costs every variant shares are SipHash (`hash_one` ≈ 180 M, Sip13 ≈ 137 M)
  and my key writer (≈ 178 M).

### 5.3 (c) As (b), with 20 % of the keys padded by 24 bytes (over the bound)

Each run prints `50000 keys, most 42, 528890 bytes, found 10007276, check 97a6d0ee9c9749a0`.

| variant | Ir | Bc | Bcm | allocations |
| :--- | ---: | ---: | ---: | ---: |
| heap key per operation | 1,039,771,132 | 116,488,734 | 2,469,424 | 2,000,023 |
| heap, looked up by `&str` | 749,438,389 | 62,250,500 | 2,369,755 | 50,023 |
| common key per operation | 923,785,653 | 92,566,451 | 4,079,460 | 399,699 |
| common key, looked up by `&str` | 748,110,167 | 63,391,344 | 2,642,275 | 10,023 |

- Once some keys exceed the bound, the common form builds those keys on the heap
  again on every operation (399,699 allocations), and it mispredicts more
  (4.1 M against 2.5 M).
- With view lookups it is level with the heap (−0.2 %).
- A compile-time inline form cannot be chosen here at all, because nothing
  bounds the long keys. This is the issue's "the gain can vanish".

### 5.4 wordfreq (from the issue comment of 2026-12-23, not re-measured)

`benches/memory/wordfreq/main.nika` builds `f"w{next(state) % 50_000}"` and
counts each word with `counts.entry(word).and_modify fn (c) { c += 1 }.or_insert(1)`,
one million words. Output: `50000 words, most 42, 288890 bytes`.

| build | Ir | allocations |
| :--- | ---: | ---: |
| Nikaia | 714,332,828 | 1,000,023 |
| tuned Rust | 576,652,389 | 50,028 |
| idiomatic Rust | 1,048,410,686 | 1,999,827 |

- Nikaia takes 1.24 times tuned Rust's instructions.
- Its largest costs are `main` 112 M, SipHash `hash_one` 91 M, `fmt::write` 77 M
  and `PlacedVec<u8>::grow` 71 M. The last is #4772's grow.
- The allocation counts give the shape: Nikaia allocates once per word, an owned
  key per `entry`. Tuned Rust allocates once per distinct word, which is option F.

## 6. Options, with consequences

The issue's options are A-D. E, F and G are added because the measurement points at them.

**A — nothing, as today.**
- Lowering: none.
- Value size: 24 B.
- Cost: every kept short text is an allocation in the block. wordfreq stays at one allocation per word until F or G.

**B — inline where the bound follows from the type** (F5): a literal, an
integer or `bool` converted to text, and an f-string whose pieces and holes are
all bounded, with a sum of at most N.
- *Lowering*: a new `nikaia_std` type, for example `InlineText` (a length byte and N bytes),
  chosen per position in the D13 pass. That pass already walks every position to a fixpoint;
  it would carry a bound beside the kind. An f-string into an inline position
  is written into the value's bytes directly, with no `format!` and no heap.
- *Value size*: 24 B at N = 23, the same as `Text` (F6).
- *D2 / D13*: a fourth tier beside own / view / either, chosen the same way, by
  what flows in. A literal is bounded (its length), so a position that only
  literals and bounded f-strings fill could be inline instead of `EitherText`.
  The literal would be copied in, at most 23 bytes, which is cheaper than the branch on every read.
  Views of unbounded text (a cut, a parameter) stay as D13 says.
- *Where bounds meet* (a list, `??`, `if`/`else`, a match, a parameter that
  several callers fill, a list linked by D16): the position's bound is the
  maximum of everything that flows in, over the same fixpoint. One unbounded
  inflow makes the whole linked set heap, as today. For
  `fn label(n: i64, name: String?) -> String { return name ?? f"#{n}" }`,
  `name` is unbounded, so the result stays heap, and `f"#{n}"` is the one
  allocation it is today (sized ahead after #4772). The draft makes this a
  rule: **no conversion between inline and heap is ever inserted**. A
  position that would need one is heap, so B is never worse than A.
- *`&str` parameters (D5, D11)*: free; an inline value lends its own bytes
  and its length.
- *Hash and equality*: they must be those of the text, so that a lookup by `&str`
  finds an inline key (as in measurement (b), through `Borrow<str>`).
- *Published positions (D22-D24) and edges to `std` or a described crate that
  take `String`*: unchanged. A value that flows there makes its position heap, by
  the rule above, so the edge costs nothing new.
- *Observable*: no output changes, and `.clone()` stays the only copy that is
  written. **One effect is observable:** fewer bytes are drawn from a task's
  memory budget (ADR-327), so a task that ran out of budget before may now
  finish. Under the current ADRs this is not a behaviour the program can
  rely on, but the owner should confirm it (Q3).
- *Measured gain*: case (a) −48 % Ir, case (b) −0.9 % once F is built.
  Both are against glibc; the Nikaia figures are owed (§9).
- *Variant B′*: bounds from value ranges the solver proves, so that
  `% 50_000` gives 5 digits instead of 20. This matters only for f-strings with several
  holes that would pass 23 bytes by type but not by range. It is not needed for the first build.

**C — bounds from a grammar as well** (`digit{1,3}`, `YYYY-MM-DD`).
- It is the same mechanism as B, with the bound taken from the rule.
- There is **no occurrence** in our code (F3): bounded tokens are parsed into
  numbers. It can be deferred at no cost.

**D — a run-time small-string form as the owned default** (like `compact_str`).
- *Lowering*: `Text` becomes a tagged 24-byte union.
- *Value size*: unchanged.
- *Cost*: every read of every owned text pays a branch, which is v2 §3's option A
  again, rejected for that reason.
- *Measured*: +23 % over the compile-time form in (a) and +12 % in (b) with owned
  probes. In (c) it allocates again for every long key on every operation.
- It has one strength, that it needs no proof. That strength is worth something only where
  nothing is proved, and there (c) shows it is level with F at best.

**E — inline only for map keys or struct fields.**
- This is B restricted to the place where comparing and hashing benefit.
- Measurement (b) says the benefit there is 1 % once F is built.
- It adds no simplicity over B; B's rule is per position anyway.

**F — a key built only to be looked up is built on the stack.** Where an
f-string's value flows only into a map's `entry`, `get`, `contains` or `insert`
key, it is formatted into a stack buffer, sized from its bound or grown on the
stack up to a limit, and looked up as a `&str`. It is copied into the block only when
a new key is inserted.
- *Lowering*: an `entry_ref`-shaped call in `nikaia_std`'s map, plus a stack
  formatter. No change of representation, no new tier, nothing for D13.
- *Observable*: none.
- *Unbounded text*: it works there too, with a stack buffer and a heap fallback past it.
- *Measured*: −29 % Ir and 2,000,020 → 50,020 allocations in (b). In
  wordfreq it would take Nikaia from one allocation per word to one per distinct
  word, the shape of tuned Rust.

**G — size an f-string ahead** (#4772, already filed).
- The literal pieces' total is known at compile time, and a hole of bounded type
  adds its bound, so the buffer is allocated once at the right size and never grown.
- It removes wordfreq's `PlacedVec<u8>::grow` (71 M) and the realloc per label.
- It is no representation change.
- It is the base every Nikaia measurement of B and F needs, which is why they are
  owed until it lands.

## 7. Three related ideas, placed

1. **Reserve room after an f-string's literal start, so the start is not copied.**
   A literal lives in static memory. Text of its own that begins with it needs
   its own buffer, so the start is copied once in every case; for a few bytes
   that copy is a dozen instructions. The cost that matters is the allocation
   and the grow, and **G** removes the grow by reserving the whole length at once.
   Where the value is only printed, F1 shows that no text is built at all.
2. **Build on the stack first, allocate once more is known.** This is **F**
   for map keys, and more generally G's stack form. Format into a stack
   buffer, then either use it as a view (lookups, comparisons, an argument to a
   reading parameter) or copy it once, at its final size, where it is kept. In
   (b) this is the largest single gain measured (−29 %).
3. **Store short text instead of a reference to it.** This is **B**. It pays where many
   short owned texts are made **and kept** (a: −48 %), and it is the third step,
   after F and G, because it needs the bound pass and a new type below.

## 8. How others do it (*from memory*, not checked)

| Language / tool | Its answer | Chosen at | What it costs there |
| :--- | :--- | :--- | :--- |
| Rust `smol_str` | 24 bytes, inline up to 23, else `Arc<str>`; immutable | run time | a branch on every read; clone is O(1) |
| Rust `compact_str` | 24 bytes, inline up to 24, the tag hidden in the last byte's invalid UTF-8 range; mutable | run time | a branch on every read and write; crate dependency |
| Rust `arrayvec::ArrayString<N>` | fixed capacity N, length beside it | compile time, by the programmer | N bytes always; overflow is an error or a panic |
| Rust `heapless::String<N>` | the same, `no_std`; `push` returns `Err` past N | compile time, by the programmer | N bytes always; the programmer chooses N |
| C++ libc++ `std::string` | 24 bytes, up to 22 chars inline; a bit in the first byte tells short from long | run time | a branch on every `data()` / `size()` |
| C++ libstdc++ `std::string` | 32 bytes, up to 15 chars in a local buffer; the pointer always points to the bytes | run time | no branch on read, but 32 bytes, and the value is not trivially relocatable |
| Swift `String` | 16 bytes, up to 15 UTF-8 bytes inline, discriminator bits in the top byte | run time | a branch on most operations, hidden behind the stdlib |
| Go `string` | pointer and length, no inline form; the compiler uses a 32-byte stack buffer when a conversion does not escape | compile time (escape analysis), for temporaries only | a heap allocation for every string that escapes |
| Java `String` | always a heap object; compact strings (JDK 9) choose Latin-1 or UTF-16 **encoding** | run time (a coder field) | an object header per string; the coder is a branch, not an inline form |
| Zig | no string type; `std.BoundedArray(u8, N)` (since deprecated, I believe) or `std.fmt.bufPrint` into a caller's buffer | compile time, by the programmer | the programmer writes N and handles overflow |

None of them makes the choice the way B would, at compile time **by the compiler
from a proof**. The run-time forms (smol_str, compact_str, C++, Swift) pay a
branch everywhere, which is what D measures (+12 to +23 %). The compile-time
forms (arrayvec, heapless, Zig) make the programmer write N and handle overflow,
which Nikaia's one text type rules out (v2 D1). Go's stack buffer for
non-escaping temporaries is the nearest to F.

## 9. Measured after #4772

Callgrind under `io-method = "blocking"`, `opt-level=3`, `codegen-units=1`,
`--cpu=x86-64-v3`, a static binary (`docs/measuring.md`). Allocations are
counted with `mem::allocations()`, because the block allocator is inlined.
Every output line equals the Rust reference's. The sources are in the appendix.

| Program | Nikaia Ir | Bcm | Allocations | Rust reference (§5) |
| :--- | ---: | ---: | ---: | :--- |
| wordfreq | 684,009,054 | 668,917 | 1,000,023 | tuned 576,652,389, 50,028 allocations: Nikaia is 1.19× |
| (a) a million `f"{v}"` kept | 522,864,625 | 3,324,609 | 1,000,035 | heap 525,408,582; inline 272,194,307 |
| (b) map of short keys | 1,057,377,446 | 1,328,542 | 2,000,020 | heap per op 1,008,727,797; F 719,305,047 |
| (c) (b) with 20 % long keys | 1,186,266,599 | 2,308,459 | 2,000,020 | heap per op 1,039,771,132 |

#4772 took wordfreq from 714,332,828 to 684,009,054 Ir (−4.2 %).

**Where the instructions go.**

- **Formatting an integer hole goes through `core::fmt`.** `__nikaia_sized_format!`
  hands `format_args!` to `core::fmt::write`, which calls `Display`, `pad_integral`
  and `Text::write_str` for every hole.
  - In (b) this is about 466 M of 1,057 M (44 %).
  - In (a) it is about 217 M of 523 M.
  - In wordfreq it is about 233 M of 684 M.
  - Rust's hand digit writer did the same work in about 178 M in (b).
  - This is not a representation question, and is filed on its own
    (*An f-string's integer hole is written through core::fmt*, #6089).
- **Freeing a text costs about 158 Ir** in (a): `give_back_elsewhere`,
  `give_chained`, `give_back`, `__rust_dealloc` and `placed::free`, 158 M for a million texts.
  The allocator's share that B removes (F8) is therefore real in Nikaia too.
- **(c) mispredicts indirect branches**: 2.3 M, against 0.2 M in (b). They are in
  `main` and `fmt::write`, from the two f-string shapes alternating.
- **wordfreq hashes for 156 M** (`hash_one` 91 M, `Hasher::write` 65 M). F does
  not change this; one hash per lookup stays.

**What this means for the options.**

- **F still pays.** In (b), 2,000,020 allocations stand against the 50,020 that F
  leaves. With the formatting fixed as well, F's gain in Rust (−29 %) is the
  figure to expect.
- **B pays in (a)** only after the formatting is fixed. Of (a)'s 523 M, freeing is
  158 M and formatting 217 M.
- **The order is: the integer-hole writer, then F, then B**, each measured on these
  four programs.

Still owed:

- [ ] F prototyped in the lowering and measured on wordfreq and (b).
- [ ] B prototyped (an `InlineText` in `nikaia_std`) and measured on (a).
- [ ] `compact_str` and `smol_str` themselves; only my own run-time `Common` enum was measured.
- [ ] A count by the compiler of stored f-strings whose holes are all bounded,
      to replace F2's eyeballed 10 %.

## 10. Risks

- **The gain vanishes at joins.** One unbounded inflow anywhere in a linked set
  of positions makes the whole set heap. In our code ≈ 10 % of the stored f-strings
  are integer-only (F2, eyeballed), and most are not in hot loops. **B may
  pay little in practice**, and that is the main risk of B.
- **Rust numbers overstate the gain.** They are measured against glibc `malloc`;
  Nikaia's block is cheaper (F8).
- **A second representation below `String`** is a new lowering path, a new
  `nikaia_std` type, and a tier the D13 pass must carry. Every method of text must work
  on it (through `&str` this is mechanical, but it is code to keep).
- **Hash and equality must match `str`'s exactly**, or a lookup by view
  silently misses. The tests must cover a key put in inline and looked up by
  `&str`, and the reverse.
- **The memory budget (ADR-327)** sees less memory drawn (Q3).
- **F's risk** is small: it is a lowering of one call shape, with a fallback to
  today's form.

## 11. Recommendation

1. **G first** (#4772, already filed). It is the base of every Nikaia number.
2. **Decide F now and build it after G.** It is a lowering decision with no
   representation change and nothing observable. It gave the largest gain measured
   (−29 %, 2 M → 50 k allocations), and it helps unbounded text too.
3. **Decide B in principle, with N = 23 and the never-worse rule** (no conversion
   between inline and heap is ever inserted). Build it only if the Nikaia analogue
   of (a), measured after G, still shows the allocator as a large share. The
   draft below is written that way.
4. **Defer C and B′.** C has no occurrence in our code; B′ is needed only past 23 bytes.
5. **Reject D.** It costs +12 to +23 % against the compile-time form, and its reasons are
   v2 §3 option A's.

## 12. Questions for the owner

- **Q1.** Is F, the stack-built lookup key copied only on insert, approved as a
  lowering decision (draft D45)? *Recommended: yes.* **Approved by the
  owner, 2026-12-28.** Integer holes are written by our own digit writer on
  every formatting path (owner, 2026-12-28), *An f-string's integer hole is
  written through core::fmt* (#6089).
- **Q2.** Is B approved in principle: inline at N = 23, chosen by the compiler,
  never worse than heap (draft D46-D50), with the build gated on the Nikaia
  measurement? *Recommended: yes, gated.*
- **Q3.** Is it right that drawing less from a task's memory budget is not an
  observable change (draft D50)? *Recommended: yes.*
- **Q4.** Is D, a run-time small-string form for all owned text, rejected?
  *Recommended: yes.*

## Appendix: files of this measurement

All are in `/tmp/claude-0/s/019106417732/scratchpad/inline-text/`, not in the
repository. The built binaries were deleted to save disk; the sources rebuild them.
The Nikaia analogues of §9 are in `/tmp/claude-0/s/019106417732/scratchpad/m759/`
(`a`, `b`, `c`, `wf`, each with an `…m` variant that counts allocations).

| Path | What it is |
| :--- | :--- |
| `src/common.rs` | counting allocator, splitmix64, digit writer, `Inline20`, `Inline16`, `Common` (24-byte run-time form), fnv check |
| `src/a_ints.rs` | measurement (a); `--cfg heap_std` / `heap_exact` / `inline` / `common` |
| `src/b_keys.rs` | measurements (b) and (c); `--cfg heap` / `heap_view` / `inline` / `inline_view` / `common` / `common_view`; (c) runs with the arguments `1000000 50000 200` |
| `run.sh` | the build flags and the callgrind runs |
| `results/*.cg.out` | raw callgrind output, one per variant |
| `results/*.annotate.txt` | `callgrind_annotate --inclusive=no` of most of them |
| `results/*.stdout`, `results/*.log` | the output checked identical; the allocation counts |
| `nika/probe1.nika`, `nika/probe1.rs` | the lowering probe of F1 and what it lowers to |
| `nika/ex1.nika`, `ex2.nika`, `ex3.nika` | the examples of §1, §6 and the draft, checked and run |

## Draft: the text-representation ADR, v3

*A draft for the owner's decision round. It is not in the index, and it is not a file of
its own. When it is accepted, it becomes `adr-text-representation-v3.md`: v2
whole, with these decisions added after D44 and §3, §5 and §6 extended.*

**Status:** Proposed
**Date:** —
**Answers:** may text the compiler proves short be stored inline, and may a
key built only to be looked up stay on the stack?
(*Text the compiler proves short: an inline representation chosen at compile
time (#759)*)
**Supersedes / Related:**
- ADR-text-representation-v2: everything holds; D13's three tiers gain a fourth, below `String` only.
- *An f-string's text is not sized ahead (#4772)*: the sizing these rules build on.
- ADR-327 D12: the block that inline text does not draw from.
- ADR-258: the weights.

### 1. Question

Where the compiler proves a text's maximum length, or proves that a text is
built only to be looked up, may it keep that text off the heap, choosing this
itself and never visibly? Without an answer, every short text kept or looked up is an
allocation. In wordfreq that is one allocation per word against tuned Rust's one per
distinct word (decision basis §5.4).

### 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| C++ libc++ / libstdc++ | inline up to 22 / 15 chars, decided at run time | a branch on every access (libc++), or 32 bytes (libstdc++) | from memory, not checked |
| Swift | inline up to 15 UTF-8 bytes, decided at run time | a branch on most operations | from memory, not checked |
| Rust `compact_str`, `smol_str` | inline up to 24 / 23 bytes, decided at run time | a branch on every read; measured on a hand-written equivalent: +12 to +23 % | from memory; decision basis §5 |
| Rust `arrayvec`, `heapless`, Zig | a capacity the programmer writes | the programmer handles overflow | from memory, not checked |
| Go | a 32-byte stack buffer for conversions that do not escape | heap for everything that escapes | from memory, not checked |

### 3. Options weighed

| Option | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A — nothing | yes | — | short kept text pays an allocation | yes | nothing to undo |
| **B — inline by proved bound, never worse** | only proved positions change | yes, in the D13 pass | none: unproved positions are as today | a fourth tier chosen like the three | remove the tier; programs unchanged |
| C — bounds from grammars too | as B | yes | none | as B | as B; no occurrence today |
| D — run-time small-string default | **no**: every owned text pays a branch | — | +12 to +23 % measured | repeats v2 §3 option A | a representation change of all text |
| E — inline only for keys and fields | as B | yes | none | a special case of B | as B |
| **F — lookup key built on the stack** | only lookups change | yes | none | a lowering, no tier | remove the lowering |

### 4. Decision

**D45 — A text built only to be looked up is built on the stack** (approved by the owner, 2026-12-28). An `f"…"`
whose value flows only into a map's lookup or entry key is formatted into a
stack buffer and handed over as a view. It is copied into the task's block, once and at
its final size, only when an entry is inserted. Past the stack buffer's limit
it is built as today.

**D46 — A position whose every inflow is proved at most 23 bytes is inline
below.** Its value is a length byte and 23 bytes, 24 bytes in all, as large as
text of its own, with nothing behind it. The compiler chooses this in D13's pass,
beside the kind, and it is never written in a program.

**D47 — A bound comes from what flows in.**
- A literal is its length.
- An integer converted to text is its type's widest text: `i8` 4, `u8` 3, `i16` 6, `u16` 5, `i32` 11, `u32` 10, `i64` and `u64` 20.
- A `bool` is 5.
- An `f"…"` is the sum of its literal pieces and its holes' bounds.
- Anything else has no bound: a float, a view, a parameter, a call's result that is not itself an inline position.

**D48 — No conversion between inline and heap is ever inserted.** Where
positions meet, the bound is the maximum of all that flows in, over the same
fixpoint. This covers a join by `if` / `else`, `??` or `match`, a list item, a list linked by
D16, and a parameter filled from several calls. If anything that flows in has no bound, or a value
flows into a position that is not inline (a published position, D22-D24, or a
`String` taken by `std` or a described crate), every linked position stays as
D13 says. So an inline position never costs more than it does without this
rule.

**D49 — Inline text reads as its text.** It is lent as a `&str` at no cost (D5, D11);
it hashes and compares exactly as its text, so a lookup by a view finds it;
`.clone()` copies its bytes (D7); every method of text reads through it.

**D50 — Nothing a program can observe changes.** Output, errors and the one
written copy are as before. That a task draws less from its memory budget
(ADR-327) is not a behaviour a program can rely on. The ledger's report names
the inline positions and why each is inline, as D35 and D41 name gives and
decodings.

*Example (checked with `scripts/probe.nika`; it prints `7 words, w3 14`):*

```nika
use std::collections

fn main() throws {
	let mut counts: collections::HashMap[String, i64] = collections::HashMap()
	for i in 0..<100 {
		let word = f"w{i % 7}"
		counts.entry(word).and_modify fn (c) { c += 1 }.or_insert(1)
	}
	let hits = counts.get("w3") ?? 0
	println(f"{counts.len()} words, w3 {hits}")
}
```

Under D45, `word` is built on the stack and copied seven times, once per new key.
Under D46-D47, it is at most 21 bytes, so the map's key position is inline
and nothing is placed in the block at all. The ledger reports both.

### 5. Consequences

- `nikaia_std` gains:
  - an inline text type with `Deref<Target = str>`, `Borrow<str>`, and `Hash` / `Eq` as `str`;
  - a stack formatter;
  - a lookup-by-view entry on its map.
- D13's pass carries a bound per position.
- The emitter writes an f-string into an inline position directly into the value's bytes.
- The tests cover:
  - a key put in inline and looked up by a view, and the reverse;
  - a join of a bounded and an unbounded value (it stays heap);
  - a list linked across a call.
- Measured gain to expect (hand-written Rust against glibc, decision basis §5):
  - D45: −29 % instructions on a map of short keys;
  - D46: −48 % on a list of a million kept number texts.
  - Nikaia after #4772 (decision basis §9): (b) 1,057 M and 2,000,020 allocations,
    (a) 523 M; 44 % of (b) is the integer-hole formatting, which is fixed on its own.

### 6. What this does not decide

- **Bounds from grammars** (a bounded token kept as text): there is no occurrence yet; the same
  rule would take the bound from the rule when one appears.
- **Bounds from value ranges** the solver proves (`% 50_000` as 5 digits).
- **An inline bound other than 23**, for example 15 for two-register keys.
- **A run-time small-string form** for text nothing bounds: rejected here (option D),
  for the reason v2 §3 rejected option A.
- **A float's text**: it has no small bound.
