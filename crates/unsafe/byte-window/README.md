# byte-window

A buffer's free room as two pointers, so that the common append is a compare
and a copy, with no borrow flag, no bounds check and no length to rebuild. No
dependencies, `no_std` with `alloc`.

```rust
static OPEN: byte_window::Gate = byte_window::Gate::new(0);
let window = byte_window::Window::new();
window.give(vec![0; 16], 0, true);
assert!(window.put(b"hello", true, &OPEN));
let (mem, used) = window.take();
assert_eq!(&mem[..used], b"hello\n");
```

The caller is `nikaia-std`'s standard output (`io.rs`,
[ADR-output-buffering-v1](../../../docs/specification/adr/adr-output-buffering-v1.md)
D5.1): one `Window` per thread, in a `const` thread-local with no destructor,
holding the 64 KiB buffer's memory between the buffer's borrows. A `print` of
text or `Bytes` outside every call copies into the open window (`put`); a
formatted `print` closes it for the call and formats into it (`put_in`); the
rare ways take the memory out by value (`take`), work on a plain `Vec<u8>` and
give it back (`give`). Safe Rust reaches the same memory only through a
`RefCell` and a `Vec`'s length and bounds check per piece: 33.0M against the
tuned `BufWriter`'s 18.6M instructions for 1M prints of 64 bytes (#3838).
This crate holds that append and nothing else
([ADR-218](../../../docs/specification/adr/adr-218.md) D1, D4).

## Every `unsafe`, and why it is sound

The invariant every method keeps: `cap` is 0 and `base`, `cur` and `stop` are
one pointer that owns nothing, or `base` is the pointer of a `Vec<u8>` of
length `len` and capacity `cap` the window owns, `stop` is `base + cap`,
`base <= cur <= stop`, and `base..max(len, cur - base)` is initialized; `end`
is null (closed) or `stop` (open).

| where | what | why it holds |
| :--- | :--- | :--- |
| `put` | `copy_nonoverlapping` of the piece to `cur`, and a line end after it | `cur + n` plus the gate's word is below `end`, so the window is open (`end` is `stop`) and the bytes lie in the memory it owns; nobody else reaches that memory (it leaves the window only by value, through `take`), so it does not overlap the piece. The sum cannot wrap: on x86-64 by the address space's bounds, written out at `limit`; elsewhere it is checked |
| `put_in` | `copy_nonoverlapping` of the piece to `cur` | `data.len() <= stop - cur` (`cur <= stop` by the invariant, so no wrap); the same ownership argument; with no memory only an empty piece passes, a copy of 0 bytes to a dangling pointer |
| `taken` | `Vec::from_raw_parts(base, len, cap)` | `base` and `cap` are those of the `Vec` the window owns and its first `len` bytes are initialized (the invariant, `len` raised to what the puts wrote); `cap` is set to 0 first, so the `Vec` is rebuilt once |
| `give` | `base.add(used)`, `base.add(cap)` | `used <= len <= cap` and `cap` bytes are allocated at `base`; with `cap` 0 both offsets are 0 |

The window has no destructor (a `const` thread-local's must not have one to
cost no check): memory it holds when its thread ends leaks unless its owner
takes it back, which `nikaia-std` does in its buffer's own destructor.

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

The tests fill a window to one byte short of its end, close and open it with
the gate and by hand, give memory back with its text and grow it, reach into
a `Vec`'s spare capacity, and take and give with no memory: Miri sees every
copy stay inside the allocation and every `Vec` rebuilt once.
`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.
