//! The wasm backend: a module has no sockets (ADR-284 D22), so each
//! primitive says `Unsupported`. The runtime's Nikaia names `net::raw` in
//! every build, so the list must exist there; nothing reaches it.

use std::io::{Error, ErrorKind, Result};

use crate::{Ip, Shut};

/// A socket that cannot exist: no call here makes one.
#[derive(Debug)]
pub struct Socket {
    _never: (),
}

fn unsupported<T>() -> Result<T> {
    Err(Error::new(
        ErrorKind::Unsupported,
        "sockets are not there on wasm",
    ))
}

pub fn socket(_v6: bool) -> Result<Socket> {
    unsupported()
}
pub fn bind(_socket: &Socket, _ip: Ip, _port: u16) -> Result<()> {
    unsupported()
}
pub fn listen(_socket: &Socket, _backlog: i32) -> Result<()> {
    unsupported()
}
pub fn connect(_socket: &Socket, _ip: Ip, _port: u16) -> Result<bool> {
    unsupported()
}
pub fn accept(_socket: &Socket) -> Result<Option<Socket>> {
    unsupported()
}
pub fn read(_socket: &Socket, _into: &mut [u8]) -> Result<Option<usize>> {
    unsupported()
}
pub fn write(_socket: &Socket, _bytes: &[u8]) -> Result<Option<usize>> {
    unsupported()
}
pub fn shutdown(_socket: &Socket, _how: Shut) -> Result<()> {
    unsupported()
}
pub fn close(_socket: Socket) -> Result<()> {
    unsupported()
}
pub fn local_address(_socket: &Socket) -> Result<(Ip, u16)> {
    unsupported()
}
pub fn peer_address(_socket: &Socket) -> Result<(Ip, u16)> {
    unsupported()
}
pub fn pending_error(_socket: &Socket) -> Result<()> {
    unsupported()
}
pub fn resolve(_host: &str) -> Result<Vec<Ip>> {
    unsupported()
}
