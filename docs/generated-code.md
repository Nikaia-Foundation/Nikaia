# What the emitter writes into a program, and what it costs

**Date:** December 13, 2026
**Status:** a measurement, and the decision per helper it led to (#3558).
**Related:** [ADR-218](specification/adr/adr-218.md) D1 (the `proven::*`
forms), [ADR-285](specification/adr/adr-285.md) D5 (the checks the language
asks), [docs/measuring.md](measuring.md) (how to count)
**What ran:** every `.nika` of `tests/compiler/tests/` and `benches/` lowered
alone with `nikaia lower -o` at `cefdbf0fe` (2 683 of 3 346 test programs and
34 bench files lowered; the rest are refusal tests or need their project), the
helper calls counted in the `.rs`; and a scratch crate of one
`#[inline(never)]` loop of 10^6 turns per form, built as
`crates/orchestrator/src/project.rs` builds a program, counted with callgrind

**The conclusion, first:** the helpers cost nothing at `opt-level=3`: LLVM
inlines them and merges several with the plain form into one function. At
`opt-level=0`, the default of `nikaia run` and `nikaia test`, a helper that is
a call where Rust has an operator costs 8 to 30 instructions a use. The one
that matters is `index::get` on a list, 30 a read; it is now Rust's own
`&xs[i]`, and a list's write Rust's own `xs[i] = v` (#3807). Three more want a type the emitter is not given (§4).

---

## 1. The method

* **Counts.** `grep -o` of `nikaia_std::MODULE::NAME(` over the lowered
  files; a count is uses in the text, not executions.
* **Kernels.** Each kernel is a `while i < n { BODY; i += 1 }` over a
  `Vec<i64>`, the block `List<i64>` a program's `Vec` is, a slice of
  `Option<i64>` and a `Text`, its inputs through `black_box`. The helper form
  and the plain Rust it stands for are two kernels with the same body
  otherwise. Callgrind `--toggle-collect=kern::NAME`, inclusive `Ir`, divided
  by the turns.
* **Profiles**, as `project.rs` renders them: `overflow-checks` off but on for
  the program, `debug-assertions = false`, `debug = 0`, `nikaia-std` at
  `opt-level=3`; the program at `opt-level=3, codegen-units=1` and at
  `opt-level=0` (the dev profile). The empty loop costs 4 and 18 `Ir` a turn,
  included in every figure below.

## 2. The helpers and their counts

Lowered `tests/compiler` and `benches/` together, the ten most frequent first.

| helper | uses | the plain Rust it stands for |
| :--- | ---: | :--- |
| `index::or` | 1 942 | `match o { Some(v) => v, None => f() }` |
| `proven::read` | 1 563 | `&xs[i]`, proved inside |
| `proven::add` | 1 349 | `a + b`, proved not to overflow |
| `index::get` | 1 083 | `&xs[i]`, `&xs[a..b]`, `map.get(&k)` |
| `proven::sub` | 328 | `a - b` |
| `index::at` | 328 | `usize::try_from(i)` with the language's message |
| `concat::plus` | 303 | `String::with_capacity` + `push_str` |
| `num::value` | 257 | `x` or `*x` |
| `proven::write` | 245 | `xs[i] = v` |
| `proven::mul` | 160 | `a * b` |
| `index::as_text` | 134 | `&s[..]` / `s.as_str()` |
| `count::of` | 129 | `n as usize` after a check for a negative |
| `proven::text_cut` | 87 | `&s[a..b]` |
| `index::set` | 5 (114 before #3807: a map's key, a fixed array) | `xs[i] = v` |
| `proven::text_from`, `push`, `slot` | 48, 43, 40 | `&s[a..]`, `xs.push(v)`, `&mut xs[i]` |
| `index::or_maybe` | 30 | `o.or_else(f)` |
| `proven::array`, `cut`, `extend` | 20, 16, 11 | `&xs[a..b]` as an array, as a run, `extend_from_slice` |
| `range::span`, `through` | 18, 16 | `a..b`, `a..=b` as a `Copy` span |
| `num::scalar_from`, `to_i`, `to_u` | 13, 11, 5 | `as` conversions |
| `index::get_mut` | 10 | `&mut xs[i]` |
| `proven::array_mut`, `shr`, `copy`, `shl`, `neg` | 9, 7, 6, 1, 1 | the operator |
| `index::shrunk`, `given_cut`, `cut_span` | 5 each | a cut |

Beside them, not stand-ins for an operator: `either_text::either` (~351),
`block::list` (~331), `joined::erase` (651), and the runtime's entries
(`io::println` 6 328, `error::arrived` 806, `error::started` 658, the `rt`
glue of each `main`), which carry a site or a platform call. The casts
` as i64` (2 696) and ` as usize` (2 127) are plain Rust already. No
`proven::checked::*` is written at the default setting.

## 3. What each costs

`Ir` a turn, helper form against plain form, `opt-level=3` / `opt-level=0`.
*merged*: LLVM made the plain kernel the same function as the helper's.

| form | helper | plain | at 0, the helper costs |
| :--- | ---: | ---: | ---: |
| `index::get` on a `Vec` | 10 / 58 | 10 / 50 (`xs[at(i)]`) | +8 |
| `index::get` on a `List` | 10 / 89 | 10 / 59 (`&l[at(i)]`) | **+30** |
| `index::set` on a `Vec` | 10 / 67 | 10 / 51; emitted since #3807, recounted 52 at 0, 3 unchanged | +16, **replaced** |
| `index::set` on a `List` | 10 / 74 | 10 / 60; emitted since #3807, recounted 58 at 0, 3 unchanged | +14, **replaced** |
| `index::or` on `Option<i64>` | 7 / 46.3 | 7 / 36.7 | +10; since #3771 `Or` is `#[inline(always)]` and a `match`, -10 at 0 in a one-file kernel (51.3 to 41.3 against plain 33.3, 2026-12-21), 3 unchanged |
| `index::or` to a view | 9 / 98 | 9 / 82 | +16; since #3771 -31 at 0 in the one-file kernel (84 to 53 against plain 46.3), 3 unchanged |
| `num::value` | 1.75 / 53 | 1.75 / 41; a lent loop binding emits `*x` since #3808, recounted -11 at 0 (152.6 to 141.6 M over 10^6 turns), 3 unchanged (21.08 M) | +12, **replaced** at the loop binding; since #3772 `value` and its `Value` steps are `#[inline(always)]`, -10 at 0 in a one-file kernel (55.7 to 45.7 against plain 38.7 over 10^6 reads of a `&i64`, rustc 1.100.1, 2026-12-21), 3 unchanged (2.2 M) |
| `index::as_text` | 5 / 66 | merged / 58 | +8; since #3773 through the inlined `AsText`, recounted in a one-file kernel 10^6 turns at 0 (helper before / after / plain): `String` 10 / 10 / 9, `&String` 15 / 11 / 10, `&str` 10 / 7 / 2, an owned `EitherText` 31 / 26 / 26, a viewing one 28 / 18 / 23; 3 unchanged |
| `count::of` | 8 / 23 | 5 / 19 (no check) | +4, the check |
| `concat::plus` | 291 / 1 185 | 295 / 1 172 | +13 of 1 172 |
| `either_text::either` | 14 / 82 | merged / 108 | -26 |
| `range::span`, walked 4 steps | 31 / 314 | merged / 243 | +71 |

The `proven::*` forms against the checked plain form (the one an unproved
place gets), and the wrapping one where it is the comparison:

| form | proven | checked | wrapping |
| :--- | ---: | ---: | ---: |
| `read` | 6 / 48 | 8 / 47 | |
| `write` | 6 / 56 | 8 / 48 | |
| `slot` | 9 / 55 | 11 / 54 | |
| `add`, `sub` | 7 / 30 | 8 / 33 | 7 / 28 |
| `mul` | 7 / 31 | 8 / 34 | 7 / 29 |
| `shr`, `shl` | 9 / 33 | 11 / 35 | |
| `neg` | 8 / 22 | 8 / 27 | |
| `cut` | 7 / 60 | 11 / 59 | |
| `array` | 6 / 27 | 11 / 81 | |
| `array_mut` | 6 / 26 | 11 / 93 | |
| `copy` | 9 / 40 | 12 / 110 | |
| `text_cut` | 6 / 98 | 18 / 171 | |
| `text_from` | 6 / 85 | 13 / 132 | |
| `push` | 7.75 / 69 | 12 / 61 (grows) | |
| `extend` | 10.5 / 63 | 15 / 129 | |

At 3 every `proven::*` form is as cheap as the wrapping operator or cheaper
than the checked one; at 0 the reads and writes cost up to 8 more than an
index, and the cuts and copies half of the checked form.

## 4. The decision

| helper | decision | why |
| :--- | :--- | :--- |
| `index::get`, a list's read | **replaced** | `(&xs[i])` (3b5445b1), -30 `Ir` a read at 0, the same at 3; the checker names the base (`list_indices`) |
| `index::get`, a map's key, a cut, a fixed array | keep | a map answers `T?`; a cut goes through `at(a..)`; a fixed array's constant index past the end is a rustc build error (`unconditional_panic`), the language's is a stop at run time |
| `index::set`, a list's write | **replaced** | `(xs)[i] = v` (#3807, "An indexed write to a list is Rust's own `xs[i] = v`"), -16 / -17 `Ir` a write at 0 (68 to 52 on a `Vec`, 75 to 58 on a `List`, 2026-12-14), the same at 3; on the read's fact (`list_indices`) |
| `index::set`, a map's key, a fixed array | keep | as the read's |
| `index::or` | keep, fact missing (#3808); **inlined** (#3771) | +10 to +16 at 0 before #3771, which inlines the helper and its `Or` and writes each as a `match`, so the call chain (`or`, `Or::or`, `copied`, `unwrap_or_else`) that a program's opt-level 0 instantiated is gone and what is left is the fallback's closure; a `match` needs the option's Rust type (owned, `&T` copied, a view, `EitherText`, a block's `Text`, a stream's `Held`), and the checker names only the language's `T?`, so no fact exists to emit it from |
| `num::value`, a lent loop binding | **replaced** | `let x = *x;` (#3808), -11 `Ir` a turn at 0, the same at 3; the checker marks the binding only where the walk lends (`copied_loop_bindings`), so the item is `&T`; it also gave rustc back an open list's element type |
| `num::value`, a compared number, a jump read, a tuple's part | keep, fact missing (#3808); **inlined** (#3772) | at opt-level 0 a plain `#[inline]` stayed the call chain `value`, `<&T as Value>::value`, `<i64 as Value>::value`; `#[inline(always)]` leaves +7 of it, so the gap is the call, not a missing fact (the same finding as #3771, #3773); `compared_numbers` stands where the type is open (#531), `copied_jump_reads` matches any `.get` (a declared one answers an owned `T?`), a lent tuple's part may be `&&T` |
| `index::as_text` | keep, fact missing (#3808); **inlined** (#3773) | +8 at 0 before #3773, which reads the key through `AsText`, a trait of each text type with `#[inline(always)]` steps, in place of std's `AsRef` calls; the plain form needs the text's Rust type, and the checker reads a mixed text as `String` (ADR-text-representation-v2 D15), so `String`, `&str`, `&String` and `EitherText` look alike at emit |
| `index::at`, `count::of` | keep | the check for a negative and its message are the language's (ADR-285 D5) |
| `proven::*` | keep | no cost at 3, a gain against the checked form (ADR-218 D1) |
| `concat::plus` | keep | within 1 % |
| `either_text::either` | keep | cheaper than the plain form at 0 |
| `range::span`, `through` | keep | a `Copy` span the language's range is; walking it is the iterator's cost, not the call's |
| the rest of §2, under 31 uses | keep | not measured; counted again when one grows |
| runtime entries (`io`, `error`, `rt`, `task`) | keep | a site or a platform call, no plain form |
