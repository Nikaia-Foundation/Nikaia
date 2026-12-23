# ADR-net-syscalls-v1: `std::net` is Nikaia over one system call per primitive; the `sockaddr` is built inside the primitive

**Status:** Accepted
**Date:** December 19, 2026 (owner's direction, 2026-12-19: step 2 after
[ADR-ip-address-v1](adr-ip-address-v1.md), option B of
[#4098](https://github.com/Nikaia-Foundation/Nikaia/issues/4098))
**Answers:** whether the system calls of `std::net` can be made from Nikaia,
so that `net::IpAddr` reaches the platform without the conversion to Rust's
`std::net::IpAddr` that [ADR-ip-address-v1](adr-ip-address-v1.md) D3 accepts
for now
**Related:**
[ADR-platform-layer-v1](adr-platform-layer-v1.md) D1-D3 - a primitive is one platform call plus its error mapping, declared in `std.contracts`, the whole list in every backend;
[ADR-ip-address-v1](adr-ip-address-v1.md) D3, §6 - the edge this record moves down;
[ADR-net-serve-v1](adr-net-serve-v1.md) D1, [ADR-http-server-v1](adr-http-server-v1.md) D2 - the socket `std` lends;
[ADR-121](adr-121.md) D4 - waiting for readiness;
[ADR-external-waits-v1](adr-external-waits-v1.md) - the `within:` deadlines;
[ADR-c-boundary-v2](adr-c-boundary-v2.md) - the way into C this record does not take;
[ADR-023](adr-023.md) D4 - `IoError`'s variants are closed

## 1. Question

`crates/nikaia-std/src/net.rs` is 752 lines of Rust over Rust's `std::net`.
Besides the system calls it holds decisions that
[ADR-platform-layer-v1](adr-platform-layer-v1.md) D2 places in Nikaia: name
resolution (`ToSocketAddrs`), the retry around `accept`, `read` and `write`
when the kernel says *not yet*, the deadlines of `within:`, a blocking
`connect`, the text form of a peer. And every address that crosses it is
converted between `net::IpAddr` and `std::net::IpAddr`
([ADR-ip-address-v1](adr-ip-address-v1.md) D3). **Can `std::net` be Nikaia
down to the system call, and where is the `sockaddr` laid out?**

## 2. How others do it

| Language | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Go | `net` is Go over its own `syscall` package, one thin file per operating system, many generated; `netip.Addr` goes straight into the `sockaddr` | a port is a new set of thin files | from memory, not checked |
| Rust | `std::net` over `std::sys::net`, per-target modules that build the `sockaddr` from `SocketAddr` | the interface is internal and moves | from memory, not checked |
| Zig | `std.net` over `std.posix`, the `sockaddr` laid out in Zig per target | per-target layouts in the portable library | from memory, not checked |

What transfers: the logic above the calls is written once; what differs per
platform stays in a thin, flat layer. What does not: Zig's per-target layouts
in the portable library, which Nikaia would have to write in `unsafe`.

## 3. Options, weighed

* **A. Keep `net.rs` on Rust's `std::net`** and move only its decisions above
  it as [#125](https://github.com/Nikaia-Foundation/Nikaia/issues/125)
  reaches them. The conversion stays.
* **B. One system call per primitive, per backend, the `sockaddr` built
  inside the primitive** from the family, the address's bytes and the port;
  everything else in Nikaia.
* **C. System calls from Nikaia through `extern "C"`**, the `sockaddr` laid
  out in Nikaia per target.

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every network program pays a conversion per address | no: resolution, retries and deadlines stay in Rust, unseen | one conversion per address | breaks platform-layer-v1 D2 | a second backend rebuilds `std::net` |
| **B** | a backend pays one small function per call | yes: every decision is Nikaia; each primitive is checked against its contract | none: the bytes go straight into the `sockaddr` | it is platform-layer-v1's own shape | a primitive that grew a decision is moved up |
| **C** | `std` pays `unsafe` and a layout per target | partly: the layouts are unchecked bytes | none | contradicts platform-layer-v1 D3 (the layer is the backend's) | a wrong layout is a silent wrong address |

B wins on D2 and D4 at no run-time cost.

## 4. Decision

### D1 — The primitives are one system call each.

`std.contracts` declares, under `net::raw`, one primitive per call:
`socket`, `bind`, `listen`, `connect`, `accept`, `read`, `write`,
`shutdown`, `close`, `local_address`, `peer_address`, `pending_error`
(`SO_ERROR`, for a connect in progress) and `resolve` (`getaddrinfo`, the
platform's resolver). Each does that one call and maps the platform's error
to `io::IoError` ([ADR-023](adr-023.md) D4); *not yet* (`EAGAIN`,
`EWOULDBLOCK`, `EINPROGRESS`) is handed back as a value the caller tests, not
as an error. Nothing in a primitive loops, retries, waits or chooses
([ADR-platform-layer-v1](adr-platform-layer-v1.md) D2).

### D2 — The `sockaddr` is built inside the primitive.

A primitive that takes or hands back an address does it as `net::IpAddr` and
an `i64` port. The primitive lays out `sockaddr_in` or `sockaddr_in6` (with
`sin_len` where the platform has it), and reads one back the same way.
Nikaia code never sees a `sockaddr`, and no address passes through
`std::net::IpAddr`. The conversion that
[ADR-ip-address-v1](adr-ip-address-v1.md) D3 accepts goes away.

### D3 — A socket is a `std` type that only primitives make.

`net::raw::Socket` holds the platform's handle (a descriptor on Unix, a
`SOCKET` on Windows). A program cannot write one from a number. The socket
is closed when it is dropped. `Listener` and `Connection` hold one.

### D4 — Waiting is one primitive over the runtime's readiness.

`net::raw::ready(socket, interest, deadline)` arms the runtime's readiness
for the socket and awaits it once ([ADR-121](adr-121.md) D4). It is the only
place the socket meets the runtime. A loop that tries a call, sees *not yet*,
waits and tries again is Nikaia.

### D5 — Everything else is Nikaia.

The following are written in Nikaia in `std`, over the primitives:
- parsing `host:port`, and resolving a host with `resolve`;
- trying each resolved address in turn;
- a non-blocking `connect` that waits for writability and reads
  `pending_error`;
- the retries of `accept`, `read` and `write`;
- the `within:` deadlines;
- `peer()` as the address's text form and the port;
- `serve` and its connection limit.

Their signatures in `std.contracts` stay as they are. Programs do not change.

### D6 — TLS stays a host library over the new socket.

`rustls` is a library, not a platform call: it reads and writes through two
small adapters over `net::raw::read` and `write`, which are the only Rust it
needs from this record. Moving TLS itself is not part of this record.

### D7 — Each backend implements the whole list.

The Unix backend (Linux and macOS) makes the calls through `libc`. The
Windows backend makes the same calls through Winsock, with its own error
mapping and its start-up done once inside the first primitive that needs it.
A target without the list fails when it is built
([ADR-platform-layer-v1](adr-platform-layer-v1.md) D3). No target keeps the
old `std::net` path.

## 5. Consequences

* `net.rs` shrinks to the primitives and the TLS adapters, and the
  conversion from ADR-ip-address-v1 D3 goes away. Its callgrind figure
  (26 Ir per `peer_addr`, 2026-12-19, [#4097](https://github.com/Nikaia-Foundation/Nikaia/issues/4097))
  is the baseline the build measures against.
* The prover sees resolution, retries and deadlines; a primitive's contract is
  all it trusts.
* A second backend writes the list of D1, nothing above it.
* The Windows half of D7 is real work; it is built in the same issue as the
  Unix half, so no target keeps two paths.
