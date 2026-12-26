//! The Unix backend: `libc`, Linux and macOS (and the BSDs).

use std::io::{Error, Result};
use std::mem::{size_of, zeroed};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};

use crate::{Ip, Shut};

/// **A socket only these primitives make** (D3): the descriptor, closed
/// when it is dropped. There is no way to make one from a number.
#[derive(Debug)]
pub struct Socket {
    fd: OwnedFd,
}

impl AsFd for Socket {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
}

impl Socket {
    fn raw(&self) -> RawFd {
        self.fd.as_raw_fd()
    }

    /// A descriptor a call just returned, which nothing else owns.
    fn owning(fd: RawFd) -> Socket {
        // SAFETY: `fd` was returned by `socket` or `accept` a moment ago and
        // is checked not negative by the caller; nothing else holds it.
        Socket {
            fd: unsafe { OwnedFd::from_raw_fd(fd) },
        }
    }
}

/// Whether `errno` says *not yet*.
fn not_yet(error: &Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::EAGAIN | libc::EINTR | libc::EINPROGRESS)
    ) || error.raw_os_error() == Some(libc::EWOULDBLOCK)
}

/// A call's `-1` read as the platform's error.
fn checked(result: libc::c_int) -> Result<libc::c_int> {
    if result < 0 {
        Err(Error::last_os_error())
    } else {
        Ok(result)
    }
}

/// **The `sockaddr` of an address and a port** (D2): `sockaddr_in` or
/// `sockaddr_in6` in a `sockaddr_storage`, and its length.
pub(crate) fn layout(ip: Ip, port: u16) -> (libc::sockaddr_storage, libc::socklen_t) {
    // SAFETY: `sockaddr_storage` is plain data, for which all zero bytes is a
    // value (an unspecified family).
    let mut storage: libc::sockaddr_storage = unsafe { zeroed() };
    let length = match ip {
        Ip::V4(bytes) => {
            // SAFETY: as above, plain data.
            let mut at: libc::sockaddr_in = unsafe { zeroed() };
            at.sin_family = libc::AF_INET as libc::sa_family_t;
            at.sin_port = port.to_be();
            at.sin_addr = libc::in_addr {
                s_addr: u32::from_ne_bytes(bytes),
            };
            #[cfg(any(
                target_os = "macos",
                target_os = "ios",
                target_os = "freebsd",
                target_os = "openbsd",
                target_os = "netbsd",
                target_os = "dragonfly"
            ))]
            {
                at.sin_len = size_of::<libc::sockaddr_in>() as u8;
            }
            // SAFETY: `sockaddr_storage` is at least as large as and aligned
            // for every `sockaddr_*`, which is what it is for.
            unsafe { std::ptr::write((&raw mut storage).cast::<libc::sockaddr_in>(), at) };
            size_of::<libc::sockaddr_in>()
        }
        Ip::V6(bytes) => {
            // SAFETY: as above, plain data.
            let mut at: libc::sockaddr_in6 = unsafe { zeroed() };
            at.sin6_family = libc::AF_INET6 as libc::sa_family_t;
            at.sin6_port = port.to_be();
            at.sin6_addr = libc::in6_addr { s6_addr: bytes };
            #[cfg(any(
                target_os = "macos",
                target_os = "ios",
                target_os = "freebsd",
                target_os = "openbsd",
                target_os = "netbsd",
                target_os = "dragonfly"
            ))]
            {
                at.sin6_len = size_of::<libc::sockaddr_in6>() as u8;
            }
            // SAFETY: as for `sockaddr_in`.
            unsafe { std::ptr::write((&raw mut storage).cast::<libc::sockaddr_in6>(), at) };
            size_of::<libc::sockaddr_in6>()
        }
    };
    (storage, length as libc::socklen_t)
}

/// **An address and a port read back from a `sockaddr`** the platform
/// filled, `None` for a family that is neither.
pub(crate) fn read_back(
    storage: &libc::sockaddr_storage,
    length: libc::socklen_t,
) -> Option<(Ip, u16)> {
    let length = length as usize;
    match i32::from(storage.ss_family) {
        libc::AF_INET if length >= size_of::<libc::sockaddr_in>() => {
            // SAFETY: the family says the storage holds a `sockaddr_in`, the
            // length says all of it was written, and the storage is aligned
            // for it.
            let at = unsafe { &*(&raw const *storage).cast::<libc::sockaddr_in>() };
            Some((
                Ip::V4(at.sin_addr.s_addr.to_ne_bytes()),
                u16::from_be(at.sin_port),
            ))
        }
        libc::AF_INET6 if length >= size_of::<libc::sockaddr_in6>() => {
            // SAFETY: as for `sockaddr_in`.
            let at = unsafe { &*(&raw const *storage).cast::<libc::sockaddr_in6>() };
            Some((Ip::V6(at.sin6_addr.s6_addr), u16::from_be(at.sin6_port)))
        }
        _ => None,
    }
}

/// `socket(2)`: a stream socket of the address's family, non-blocking and
/// closed on `exec`.
pub fn socket(v6: bool) -> Result<Socket> {
    let family = if v6 { libc::AF_INET6 } else { libc::AF_INET };
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "freebsd"))]
    {
        // SAFETY: a call with plain integers.
        let fd = checked(unsafe {
            libc::socket(
                family,
                libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
                0,
            )
        })?;
        Ok(Socket::owning(fd))
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd")))]
    {
        // SAFETY: a call with plain integers.
        let socket = Socket::owning(checked(unsafe {
            libc::socket(family, libc::SOCK_STREAM, 0)
        })?);
        flags_of_a_new(&socket)?;
        Ok(socket)
    }
}

/// Where the platform has no flags on `socket`/`accept`: non-blocking, closed
/// on `exec` and, on macOS, no `SIGPIPE` on a write to a closed peer.
#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd")))]
fn flags_of_a_new(socket: &Socket) -> Result<()> {
    // SAFETY: calls with a descriptor this owns and plain integers.
    unsafe {
        let flags = checked(libc::fcntl(socket.raw(), libc::F_GETFL))?;
        checked(libc::fcntl(
            socket.raw(),
            libc::F_SETFL,
            flags | libc::O_NONBLOCK,
        ))?;
        checked(libc::fcntl(socket.raw(), libc::F_SETFD, libc::FD_CLOEXEC))?;
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            let one: libc::c_int = 1;
            checked(libc::setsockopt(
                socket.raw(),
                libc::SOL_SOCKET,
                libc::SO_NOSIGPIPE,
                (&raw const one).cast(),
                size_of::<libc::c_int>() as libc::socklen_t,
            ))?;
        }
    }
    Ok(())
}

/// `bind(2)` at an address and a port, with `SO_REUSEADDR` set first as every
/// Unix listener has it (a port a closed server left in `TIME_WAIT` binds).
pub fn bind(socket: &Socket, ip: Ip, port: u16) -> Result<()> {
    let one: libc::c_int = 1;
    // SAFETY: `one` lives across the call and the length is its size.
    checked(unsafe {
        libc::setsockopt(
            socket.raw(),
            libc::SOL_SOCKET,
            libc::SO_REUSEADDR,
            (&raw const one).cast(),
            size_of::<libc::c_int>() as libc::socklen_t,
        )
    })?;
    let (at, length) = layout(ip, port);
    // SAFETY: `at` holds `length` bytes of a `sockaddr` and lives across the call.
    checked(unsafe { libc::bind(socket.raw(), (&raw const at).cast(), length) })?;
    Ok(())
}

/// `listen(2)` with the queue length the caller chose.
pub fn listen(socket: &Socket, backlog: i32) -> Result<()> {
    // SAFETY: a call with a descriptor this owns and an integer.
    checked(unsafe { libc::listen(socket.raw(), backlog) })?;
    Ok(())
}

/// `connect(2)`: `true` where it connected at once, `false` where it is in
/// progress (`EINPROGRESS`): wait for writability, then [`pending_error`].
pub fn connect(socket: &Socket, ip: Ip, port: u16) -> Result<bool> {
    let (at, length) = layout(ip, port);
    // SAFETY: `at` holds `length` bytes of a `sockaddr` and lives across the call.
    match checked(unsafe { libc::connect(socket.raw(), (&raw const at).cast(), length) }) {
        Ok(_) => Ok(true),
        Err(error) if not_yet(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

/// `accept(2)`: the next connection, non-blocking and closed on `exec`, or
/// `None` where there is none yet.
pub fn accept(socket: &Socket) -> Result<Option<Socket>> {
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "freebsd"))]
    // SAFETY: null address and length ask for no peer address.
    let accepted = checked(unsafe {
        libc::accept4(
            socket.raw(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
        )
    });
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd")))]
    // SAFETY: null address and length ask for no peer address.
    let accepted =
        checked(unsafe { libc::accept(socket.raw(), std::ptr::null_mut(), std::ptr::null_mut()) });
    match accepted {
        Ok(fd) => {
            let socket = Socket::owning(fd);
            #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd")))]
            flags_of_a_new(&socket)?;
            Ok(Some(socket))
        }
        Err(error) if not_yet(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// `recv(2)` into `into`: how many bytes, `0` where the peer closed, `None`
/// where there are none yet.
pub fn read(socket: &Socket, into: &mut [u8]) -> Result<Option<usize>> {
    // SAFETY: `into` is writable for its length and lives across the call.
    let read = unsafe { libc::recv(socket.raw(), into.as_mut_ptr().cast(), into.len(), 0) };
    if read < 0 {
        let error = Error::last_os_error();
        return if not_yet(&error) {
            Ok(None)
        } else {
            Err(error)
        };
    }
    Ok(Some(read as usize))
}

/// `send(2)` of `bytes`: how many went, `None` where there is no room yet.
/// No `SIGPIPE` on a closed peer: the error says it.
pub fn write(socket: &Socket, bytes: &[u8]) -> Result<Option<usize>> {
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "freebsd"))]
    let flags = libc::MSG_NOSIGNAL;
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd")))]
    let flags = 0;
    // SAFETY: `bytes` is readable for its length and lives across the call.
    let written = unsafe { libc::send(socket.raw(), bytes.as_ptr().cast(), bytes.len(), flags) };
    if written < 0 {
        let error = Error::last_os_error();
        return if not_yet(&error) {
            Ok(None)
        } else {
            Err(error)
        };
    }
    Ok(Some(written as usize))
}

/// `shutdown(2)`.
pub fn shutdown(socket: &Socket, how: Shut) -> Result<()> {
    let how = match how {
        Shut::Read => libc::SHUT_RD,
        Shut::Write => libc::SHUT_WR,
        Shut::Both => libc::SHUT_RDWR,
    };
    // SAFETY: a call with a descriptor this owns and an integer.
    checked(unsafe { libc::shutdown(socket.raw(), how) })?;
    Ok(())
}

/// `close(2)`, now: the socket is consumed, and its error is the caller's.
pub fn close(socket: Socket) -> Result<()> {
    use std::os::fd::IntoRawFd;
    let fd = socket.fd.into_raw_fd();
    // SAFETY: `fd` was owned by the socket, which is gone; nothing else
    // closes it.
    checked(unsafe { libc::close(fd) })?;
    Ok(())
}

/// One of `getsockname`/`getpeername`, read back.
fn named(
    socket: &Socket,
    call: unsafe extern "C" fn(
        libc::c_int,
        *mut libc::sockaddr,
        *mut libc::socklen_t,
    ) -> libc::c_int,
) -> Result<(Ip, u16)> {
    // SAFETY: plain data, as in `layout`.
    let mut at: libc::sockaddr_storage = unsafe { zeroed() };
    let mut length = size_of::<libc::sockaddr_storage>() as libc::socklen_t;
    // SAFETY: `at` is writable for `length` bytes, and both live across the call.
    checked(unsafe { call(socket.raw(), (&raw mut at).cast(), &raw mut length) })?;
    read_back(&at, length).ok_or_else(|| Error::other("an address of another family"))
}

/// `getsockname(2)`: the address and port this socket is bound to.
pub fn local_address(socket: &Socket) -> Result<(Ip, u16)> {
    named(socket, libc::getsockname)
}

/// `getpeername(2)`: the address and port of the other end.
pub fn peer_address(socket: &Socket) -> Result<(Ip, u16)> {
    named(socket, libc::getpeername)
}

/// `getsockopt(SO_ERROR)`: what a connect in progress ended with, as an
/// error, or nothing where it connected.
pub fn pending_error(socket: &Socket) -> Result<()> {
    let mut error: libc::c_int = 0;
    let mut length = size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: `error` is writable for `length` bytes, and both live across
    // the call.
    checked(unsafe {
        libc::getsockopt(
            socket.raw(),
            libc::SOL_SOCKET,
            libc::SO_ERROR,
            (&raw mut error).cast(),
            &raw mut length,
        )
    })?;
    match error {
        0 => Ok(()),
        code => Err(Error::from_raw_os_error(code)),
    }
}

/// `getaddrinfo(3)`, the platform's resolver: every stream address of
/// `host`, in the order it gives them. It blocks the calling thread for as
/// long as the resolver takes.
pub fn resolve(host: &str) -> Result<Vec<Ip>> {
    let name =
        std::ffi::CString::new(host).map_err(|_| Error::other("a host name with a zero byte"))?;
    // SAFETY: plain data; zero is "no flags, any family".
    let mut hints: libc::addrinfo = unsafe { zeroed() };
    hints.ai_family = libc::AF_UNSPEC;
    hints.ai_socktype = libc::SOCK_STREAM;
    let mut list: *mut libc::addrinfo = std::ptr::null_mut();
    // SAFETY: `name` is a C string, `hints` and `list` live across the call.
    let code = unsafe {
        libc::getaddrinfo(
            name.as_ptr(),
            std::ptr::null(),
            &raw const hints,
            &raw mut list,
        )
    };
    if code != 0 {
        if code == libc::EAI_SYSTEM {
            return Err(Error::last_os_error());
        }
        // SAFETY: `gai_strerror` hands back a static C string for any code.
        let said = unsafe { std::ffi::CStr::from_ptr(libc::gai_strerror(code)) };
        return Err(Error::other(said.to_string_lossy().into_owned()));
    }
    let mut found = Vec::new();
    let mut entry = list;
    while !entry.is_null() {
        // SAFETY: `entry` is a node of the list `getaddrinfo` made, not yet
        // freed.
        let node = unsafe { &*entry };
        if !node.ai_addr.is_null()
            && (node.ai_addrlen as usize) <= size_of::<libc::sockaddr_storage>()
        {
            // SAFETY: plain data.
            let mut at: libc::sockaddr_storage = unsafe { zeroed() };
            // SAFETY: `ai_addr` holds `ai_addrlen` bytes, which fit `at`.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    node.ai_addr.cast::<u8>(),
                    (&raw mut at).cast::<u8>(),
                    node.ai_addrlen as usize,
                )
            };
            if let Some((ip, _)) = read_back(&at, node.ai_addrlen) {
                found.push(ip);
            }
        }
        entry = node.ai_next;
    }
    // SAFETY: `list` is what `getaddrinfo` made, freed once.
    unsafe { libc::freeaddrinfo(list) };
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_laid_out_reads_back_the_same() {
        for (ip, port) in [
            (Ip::V4([127, 0, 0, 1]), 8080),
            (Ip::V4([10, 255, 255, 1]), 9),
            (
                Ip::V6([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]),
                443,
            ),
            (
                Ip::V6([
                    0x20, 0x01, 0x0d, 0xb8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
                ]),
                65535,
            ),
        ] {
            let (at, length) = layout(ip, port);
            assert_eq!(read_back(&at, length), Some((ip, port)));
        }
    }

    #[test]
    fn the_port_is_in_network_order() {
        let (at, _) = layout(Ip::V4([1, 2, 3, 4]), 0x1234);
        // SAFETY: the family written is `AF_INET`.
        let sin = unsafe { &*(&raw const at).cast::<libc::sockaddr_in>() };
        assert_eq!(sin.sin_port.to_ne_bytes(), [0x12, 0x34]);
        assert_eq!(sin.sin_addr.s_addr.to_ne_bytes(), [1, 2, 3, 4]);
    }

    #[test]
    fn a_short_length_reads_back_nothing() {
        let (at, _) = layout(Ip::V6([0; 16]), 1);
        assert_eq!(read_back(&at, 4), None);
    }

    /// The calls themselves: Miri runs no system call.
    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_loopback_connection_round_trips() {
        let listener = socket(false).unwrap();
        bind(&listener, Ip::V4([127, 0, 0, 1]), 0).unwrap();
        listen(&listener, 16).unwrap();
        let (ip, port) = local_address(&listener).unwrap();
        assert_eq!(ip, Ip::V4([127, 0, 0, 1]));
        assert_eq!(accept(&listener).unwrap().map(|_| ()), None);
        let client = socket(false).unwrap();
        let _ = connect(&client, ip, port).unwrap();
        let mut server = None;
        for _ in 0..1000 {
            if let Some(s) = accept(&listener).unwrap() {
                server = Some(s);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let server = server.unwrap();
        pending_error(&client).unwrap();
        assert_eq!(peer_address(&server).unwrap().0, Ip::V4([127, 0, 0, 1]));
        assert_eq!(write(&client, b"hi").unwrap(), Some(2));
        let mut into = [0_u8; 8];
        let mut got = None;
        for _ in 0..1000 {
            if let Some(n) = read(&server, &mut into).unwrap() {
                got = Some(n);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(&into[..got.unwrap()], b"hi");
        shutdown(&client, Shut::Write).unwrap();
        close(client).unwrap();
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    fn localhost_resolves() {
        let found = resolve("localhost").unwrap();
        assert!(
            found
                .iter()
                .any(|ip| matches!(ip, Ip::V4([127, ..]) | Ip::V6(_)))
        );
    }
}
