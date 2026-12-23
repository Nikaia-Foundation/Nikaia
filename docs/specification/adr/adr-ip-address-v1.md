# ADR-ip-address-v1: `net::IpAddr` Is a Nikaia Type Laid Out as Rust's, Parsed by a Grammar, and Only Handed Over at the Platform Edge

**Status:** Accepted
**Date:** December 19, 2026 (owner)
**Answers:** which type `std` offers for an IP address, and where it is built ([#4058](https://github.com/Nikaia-Foundation/Nikaia/issues/4058))
**Supersedes / Related:** [ADR-platform-layer-v1](adr-platform-layer-v1.md) D2 (a primitive holds no decision; parsing is Nikaia), D5 (the host hands values through); [ADR-net-serve-v1](adr-net-serve-v1.md) (`net::serve` and the connection a protocol stands on); [ADR-views-v5](adr-views-v5.md) (`Array[u8]` reads a whole list or a view of a run)

## 1. Question

`std` has no type for an IP address: `net::Connection::peer` hands back a
`String`, and a program that reads, compares, masks or prints an address
writes its own parser. The first external program written in Nikaia, a log
scrubber, spent about half of its tokens on one. Which type does `std` offer,
and is it a wrapper around the Rust host's type or a Nikaia type of its own?

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `std::net::IpAddr`, an enum of `Ipv4Addr` and `Ipv6Addr` holding their octets; parses only `&str` | a value type of 17 bytes; turned into a `sockaddr` at each system call | from memory, not checked |
| Go | `net/netip.Addr`, a value type written in Go over Go's own `syscall` package; the older `net.IP` is a byte slice | the address goes straight into the `sockaddr` Go builds | from memory, not checked |
| Python | `ipaddress.ip_address`, `ip_network(strict=False)` for masking | objects; parsing in Python | from memory, not checked |
| Java | `InetAddress`, which may resolve a name when made | a lookup hidden in a constructor | from memory, not checked |

What transfers: an address is a small value compared by its bytes; masking and
the canonical text form (RFC 5952 for IPv6) belong to the type. What does not:
Java's hidden lookup (a name is resolved by an explicit call), Python's objects.

## 3. Options, weighed

### Option A — A wrapper around Rust's `std::net::IpAddr`

### Option B — A Nikaia type laid out as Rust's

### Option C — Outside `std`, in a package

```nika
// the same source under A and B
let a = net::IpAddr::parse(t[cs..<ce]) ?? continue
println(f"{a.mask(24)}")
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | — | Rust's parser takes only text, so a byte filter converts first | none | breaks platform-layer-v1 D2: parsing and the text form are decisions in the host; a second backend rebuilds them | the decisions live in Rust, unseen by the prover |
| **B** | — | parses text, `Bytes` and views directly; the prover sees into it | one copy of 17 bytes where an address crosses to the Rust host, beside a system call | the type and its logic are Nikaia, the host only hands over | more to write and test (RFC 4291, 5952) |
| **C** | every network program adds a package | — | none | `Connection::peer` stays a `String` | `std` lacks a basic type |

## 4. Decision

### D1 — `net::IpAddr` is a Nikaia `enum` of `V4(Array[u8, 4])` and `V6(Array[u8, 16])`.

A value type of 17 bytes, copied freely, compared and hashed by its bytes,
usable as a map key. Its emitted Rust has the same layout as
`std::net::IpAddr`.

### D2 — Parsing, masking and the text form are written in Nikaia; the parser is a `grammar`.

`net::IpAddr::parse(text: Bytes) -> IpAddr?` reads a dotted quad or an
IPv6 address in RFC 4291 text (`::`, an embedded IPv4), from a whole `Bytes`,
a `String`'s bytes or a view of a run, and is `null` where the input is not an
address. `a.mask(bits)` keeps the first `bits` bits and zeroes the rest
(`0..=32` for V4, `0..=128` for V6; outside that it panics, and a constant out
of range is refused). The text form is the dotted quad and RFC 5952 for IPv6.
`is_v4()`, `is_v6()` and the octets are read without a call into the host.
The parameter is a lent `Bytes`, not an `Array[u8]`: a grammar entry takes
only `String` or `Bytes` (NK1282), and a lent `Bytes` takes a list, an array or
a cut of either (Part I 2.6).

### D3 — Rust appears only where an address crosses to or from the platform.

The peer of a connection, the address a listener is bound to and the address
to connect to are handed over by primitives under platform-layer-v1 D2 and D5:
one conversion between `net::IpAddr` and `std::net::IpAddr`, with no decision
in it. `net::Connection::peer_addr()` hands back `(net::IpAddr, i64)`, the
port as an `i64` because Part I has no `u16`; `peer()` keeps its `String`.

**Why.** The owner's direction: a type of our own, lowered to the host's type
in the background, with the line drawn where platform-layer-v1 draws it. The
conversion is measured when it is built (§5); A lost on D2 of platform-layer-v1
and on parsing bytes, C because every network program needs the type.

## 5. Consequences

* A program that handles addresses writes none of the parser; the log scrubber
  is the first to move, and its tokens before and after are the measure.
* The conversion at the edge is counted with callgrind on a loop of `connect`
  and `accept`, against the same loop on the host's type; it is expected to be
  a copy of 17 bytes beside a system call. A measurable difference is a reason
  for the question in §6.
* Part III's `std::net` paragraph and `std.contracts` name the type and its
  calls. The build is filed with this record.

## 6. What this does not decide

* Whether `std::net` itself is written in Nikaia over system calls (socket,
  connect, bind, accept, a readiness registration as primitives), so that a
  `net::IpAddr` goes straight into the platform's `sockaddr` and the
  conversion of D3 disappears. Decided since in
  [ADR-net-syscalls-v1](adr-net-syscalls-v1.md) (2026-12-19): yes, and the
  conversion of D3 goes away once it is built.
* Networks and prefixes as a type of their own (`ip_network` in Python): asked
  when a program needs more than `mask`.
