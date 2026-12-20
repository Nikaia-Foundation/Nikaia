//! **One system call per socket primitive**
//! ([ADR-net-syscalls-v1](../../../../docs/specification/adr/adr-net-syscalls-v1.md)
//! D1, D2, D7; ADR-platform-layer-v1 D1-D3).
//!
//! Each function makes one call (two where the platform has no flag for what
//! Linux sets in the same call) and hands back the platform's error as an
//! `std::io::Error`. *Not yet* (`EAGAIN`, `EWOULDBLOCK`, `EINPROGRESS`,
//! `EINTR`) is a value, never an error: nothing here loops, retries, waits or
//! chooses. An address goes in and comes out as its bytes ([`Ip`]) and a
//! port; the `sockaddr_in` or `sockaddr_in6` is laid out inside the call
//! (with `sin_len` where the platform has one) and read back the same way.
//!
//! The Unix backend is `libc`. A target without this list fails when it is
//! built (D7); wasm has a list that says `Unsupported`, as a module has no
//! sockets.

#![cfg_attr(not(unix), allow(unused))]

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;
#[cfg(target_family = "wasm")]
mod wasm;
#[cfg(target_family = "wasm")]
pub use wasm::*;

/// An address's bytes, in network order: what `net::IpAddr` holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ip {
    V4([u8; 4]),
    V6([u8; 16]),
}

/// Which way a socket is shut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shut {
    Read,
    Write,
    Both,
}
