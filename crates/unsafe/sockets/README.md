# sockets

One system call per socket primitive, the list of
[ADR-net-syscalls-v1](../../../docs/specification/adr/adr-net-syscalls-v1.md)
D1: `socket`, `bind`, `listen`, `connect`, `accept`, `read`, `write`,
`shutdown`, `close`, `local_address`, `peer_address`, `pending_error` and
`resolve`. `std`'s `net::raw` hands each to Nikaia with its error mapped to
`io::IoError`; everything that loops, waits or chooses is Nikaia above it
(D5). *Not yet* (`EAGAIN`, `EWOULDBLOCK`, `EINPROGRESS`, `EINTR`) is a value,
never an error.

An address is its bytes (`Ip::V4([u8; 4])`, `Ip::V6([u8; 16])`) and a
`u16` port. The `sockaddr_in` or `sockaddr_in6` is laid out inside the call,
with `sin_len` on macOS and the BSDs (D2), and read back the same way; no
address passes through `std::net`. A `Socket` is made only by `socket` and
`accept` and closes its descriptor when dropped (D3); it is `AsFd`, which is
how the runtime's readiness poller watches it (D4).

The Unix backend is `libc`. A target without the list fails when it is
built (D7): there is no Windows backend yet.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `Socket::owning` | `OwnedFd::from_raw_fd` | the descriptor was returned by `socket` or `accept` a moment ago, checked not negative, and nothing else holds it |
| `layout`, `named`, `resolve` | `mem::zeroed` of `sockaddr_*`, `addrinfo` | plain C data, for which all zero bytes is a value |
| `layout` | `ptr::write` of a `sockaddr_in`/`sockaddr_in6` into a `sockaddr_storage` | the storage is as large as and aligned for every `sockaddr_*`, which is what it is for |
| `read_back` | a `sockaddr_storage` read as `sockaddr_in`/`sockaddr_in6` | the family says which, and the length says all of it was written |
| every primitive | the `libc` call | its pointers point at locals or slices that live across the call, with the lengths of what they point at |
| `close` | `libc::close` of a descriptor taken out of its `OwnedFd` | the socket is consumed, so nothing closes it twice |
| `resolve` | walking and freeing the `getaddrinfo` list | each node is read before the one `freeaddrinfo`, and `ai_addrlen` is checked to fit the copy |

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test && cargo test --all-features
cargo clippy --all-features --all-targets -- -D warnings
cargo +nightly miri test --all-features                       # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test --all-features
```

`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.

Miri runs the layout tests; the two that make system calls (a loopback
round trip, resolving `localhost`) are left out under it.
