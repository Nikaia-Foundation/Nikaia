//! `net::raw`: **one system call per primitive**
//! ([ADR-net-syscalls-v1](../../../docs/specification/adr/adr-net-syscalls-v1.md)
//! D1-D4, ADR-platform-layer-v1 D1-D3): the `net::raw` entries of
//! `std.contracts`, each the call `crates/unsafe/sockets` makes plus its
//! error mapped to [`IoError`]. *Not yet* is a value (`null`, `false`), never
//! an error; an address is [`IpAddr`] and an `i64` port, laid out as a
//! `sockaddr` inside the call (D2). Nothing here loops, retries or chooses:
//! that is `std::net`'s Nikaia, `src/runtime/net.nika` (D5).
//!
//! It is there in a build without `async-io` too (the build-time bundle,
//! #2152), because the runtime's Nikaia is lowered once for both; there
//! [`ready`] throws, as a build-time program reaches no socket (ADR-321 D2).
use crate::bytes::Bytes;
use crate::io::IoError;
use crate::runtime::IpAddr;

/// **A socket only these primitives make** (D3), closed when dropped.
pub use sockets::Socket;

fn ip(address: IpAddr) -> sockets::Ip {
    match address {
        IpAddr::V4(bytes) => sockets::Ip::V4(bytes),
        IpAddr::V6(bytes) => sockets::Ip::V6(bytes),
    }
}

fn address((at, port): (sockets::Ip, u16)) -> (IpAddr, i64) {
    let at = match at {
        sockets::Ip::V4(bytes) => IpAddr::V4(bytes),
        sockets::Ip::V6(bytes) => IpAddr::V6(bytes),
    };
    (at, i64::from(port))
}

/// An address as an error names it: `1.2.3.4:80`, `[::1]:80`. Written only
/// where there is an error: on every call it cost a connect a third of its
/// instructions.
fn named(address: IpAddr, port: i64) -> String {
    match address {
        IpAddr::V4(_) => format!("{}:{port}", address.to_text()),
        IpAddr::V6(_) => format!("[{}]:{port}", address.to_text()),
    }
}

fn port(address: IpAddr, port: i64) -> Result<u16, IoError> {
    u16::try_from(port)
        .map_err(|_| IoError::Other(format!("{}: a port is 0 to 65535", named(address, port))))
}

fn mapped(what: &str) -> impl FnOnce(std::io::Error) -> IoError + '_ {
    move |error| IoError::of(error, what)
}

/// `socket(2)`: a stream socket of IPv6 or IPv4, non-blocking.
pub fn socket(v6: bool) -> Result<Socket, IoError> {
    sockets::socket(v6).map_err(mapped("a socket"))
}

/// `bind(2)` (with `SO_REUSEADDR`, as every Unix listener has it).
pub fn bind(socket: &Socket, address: IpAddr, at: i64) -> Result<(), IoError> {
    let port = port(address, at)?;
    sockets::bind(socket, ip(address), port).map_err(|error| IoError::of(error, named(address, at)))
}

/// `listen(2)` with the queue length the caller chose.
pub fn listen(socket: &Socket, backlog: i64) -> Result<(), IoError> {
    let backlog = i32::try_from(backlog).unwrap_or(i32::MAX);
    sockets::listen(socket, backlog).map_err(mapped("listen"))
}

/// `connect(2)`: `true` connected, `false` in progress.
pub fn connect(socket: &Socket, address: IpAddr, at: i64) -> Result<bool, IoError> {
    let port = port(address, at)?;
    sockets::connect(socket, ip(address), port)
        .map_err(|error| IoError::of(error, named(address, at)))
}

/// `accept(2)`: the next connection, `null` where there is none yet.
pub fn accept(socket: &Socket) -> Result<Option<Socket>, IoError> {
    sockets::accept(socket).map_err(mapped("accept"))
}

/// `recv(2)` into `into`, for `std`'s own loops that still read into a
/// caller's buffer (`net::Stream`): the call [`read`] makes.
pub(crate) fn read_into(socket: &Socket, into: &mut [u8]) -> Result<Option<usize>, IoError> {
    sockets::read(socket, into).map_err(mapped("a connection"))
}

/// `recv(2)` of at most `most` bytes: empty where the peer closed, `null`
/// where there are none yet.
pub fn read(socket: &Socket, most: i64) -> Result<Option<Bytes>, IoError> {
    let mut buffer = vec![0_u8; usize::try_from(most).unwrap_or(0)];
    match sockets::read(socket, &mut buffer).map_err(mapped("a connection"))? {
        Some(read) => {
            buffer.truncate(read);
            Ok(Some(Bytes::from(buffer)))
        }
        None => Ok(None),
    }
}

/// `send(2)` of `bytes` from `from` on: how many went, `null` where there
/// is no room yet.
pub fn write(socket: &Socket, bytes: impl AsRef<[u8]>, from: i64) -> Result<Option<i64>, IoError> {
    let bytes = bytes.as_ref();
    let from = usize::try_from(from).unwrap_or(0).min(bytes.len());
    Ok(sockets::write(socket, &bytes[from..])
        .map_err(mapped("a connection"))?
        .map(|written| i64::try_from(written).unwrap_or(i64::MAX)))
}

/// `shutdown(2)` of the reading half, the writing half or both.
pub fn shutdown(socket: &Socket, read: bool, write: bool) -> Result<(), IoError> {
    let how = match (read, write) {
        (true, false) => sockets::Shut::Read,
        (false, true) => sockets::Shut::Write,
        _ => sockets::Shut::Both,
    };
    sockets::shutdown(socket, how).map_err(mapped("a connection"))
}

/// `close(2)`, now.
pub fn close(socket: Socket) -> Result<(), IoError> {
    sockets::close(socket).map_err(mapped("a connection"))
}

/// `getsockname(2)`.
pub fn local_address(socket: &Socket) -> Result<(IpAddr, i64), IoError> {
    sockets::local_address(socket)
        .map(address)
        .map_err(mapped("a socket"))
}

/// `getpeername(2)`.
pub fn peer_address(socket: &Socket) -> Result<(IpAddr, i64), IoError> {
    sockets::peer_address(socket)
        .map(address)
        .map_err(mapped("a connection"))
}

/// `getsockopt(SO_ERROR)`: what a connect in progress ended with, named
/// by the address it was to, as [`connect`]'s error is.
pub fn pending_error(socket: &Socket, address: IpAddr, at: i64) -> Result<(), IoError> {
    sockets::pending_error(socket).map_err(|error| IoError::of(error, named(address, at)))
}

/// `getaddrinfo(3)`: every address of `host`, in the resolver's order.
pub fn resolve(host: &str) -> Result<crate::block::List<IpAddr>, IoError> {
    let found = sockets::resolve(host).map_err(mapped(host))?;
    let found: Vec<IpAddr> = found.into_iter().map(|at| address((at, 0)).0).collect();
    Ok(crate::block::List::from(found))
}

/// **The one place a socket meets the runtime** (D4): arm the poller
/// for reading or writing once and await it, `false` where `deadline`
/// passed first.
pub async fn ready(
    socket: &Socket,
    writable: bool,
    deadline: Option<crate::time::Instant>,
) -> Result<bool, IoError> {
    let left = match deadline {
        Some(deadline) => {
            let left = crate::time::InstantSince::since(deadline, crate::time::Instant::now());
            if left.is_zero() {
                return Ok(false);
            }
            Some(left)
        }
        None => None,
    };
    #[cfg(feature = "async-io")]
    {
        use crate::rt::{Interest, io as readiness};
        let interest = if writable {
            Interest::Writable
        } else {
            Interest::Readable
        };
        readiness::waiting(socket, interest, left)
            .await
            .map_err(|error| IoError::of(error, "waiting for a socket"))
    }
    #[cfg(not(feature = "async-io"))]
    {
        let _ = (socket, writable, left);
        Err(IoError::Other(
            "a socket is waited on only where std has its readiness (`async-io`)".into(),
        ))
    }
}
