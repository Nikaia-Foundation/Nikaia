//! `std::net` — the socket `std` lends, so a Nikaia package can speak a
//! protocol over it
//! ([ADR-net-serve-v1](../../../docs/specification/adr/adr-net-serve-v1.md) D1).
//!
//! [ADR-http-v1](../../../docs/specification/adr/adr-http-v1.md) D1's subtraction,
//! carried one item further: what was pushed out of `std` is the *protocol and
//! the framework*, and a socket is neither. It is an operating-system resource
//! of exactly the kind `fs` and `io` already own, and the `http` package is
//! Nikaia and cannot make a syscall.
//!
//! ## What pauses, and on what
//!
//! Everything that waits. `accept`, `read` and `write` give the thread up
//! rather than holding it: the socket is non-blocking, and where the kernel
//! says *not yet* this asks
//! [`crate::rt::io::waiting`]([ADR-121](../../../docs/specification/adr/adr-121.md)
//! D4) for readiness and awaits it. That is the same park `fs` uses and the
//! same one a task uses, so one thread serves many connections at
//! `user-pool = 1` exactly as it does at `yes`.
//!
//! `connect` gives the thread up too: the socket is non-blocking from the
//! start, and a connect in progress awaits writability
//! ([ADR-net-syscalls-v1](../../../docs/specification/adr/adr-net-syscalls-v1.md)
//! D5). Reading `host:port`, resolving a host with the platform's resolver
//! and trying each address in turn are Nikaia (`src/runtime/net.nika`), over
//! the primitives of [`raw`], one system call each (D1); binding is a call
//! that answers at once.
//!
//! ## What comes out of it is **untrusted**
//!
//! [ADR-010](../../../docs/specification/adr/adr-010.md) D2, and this is the
//! first source in `std` that is: every other one is the operator's own — a
//! file they named, a pipe they connected, the arguments they typed. `std`'s
//! own ledger predicted this one by name.

use crate::time::Instant;

use crate::bytes::Bytes;
use crate::io::IoError;
use crate::tls::Session;
pub use crate::tls::Tls;
use raw::Socket;

/// How much one `read` asks the kernel for.
///
/// **One page-sized buffer per read and not a reusable one**, which is the
/// allocation `Bytes` costs here: what comes back is a shared buffer a program
/// may keep, so it cannot be a window into something the next read overwrites.
/// A reusable buffer is a second shape with a lifetime story of its own, and
/// what it would buy is not this step's.
const CHUNK: i64 = 64 * 1024;

/// A bound socket, waiting for connections.
pub struct Listener {
    inner: Socket,
    /// The server's TLS (ADR-net-serve-v1 D7): each accepted connection gets a
    /// session of it, its handshake run in the connection's task.
    tls: Option<std::sync::Arc<rustls::ServerConfig>>,
}

/// What a struct that holds one prints for `Debug` (#2238).
impl std::fmt::Debug for Listener {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("net::Listener")
    }
}

/// One connection, open until it is dropped.
///
/// **Dropping it closes it**, which is Rust's own answer and not a decision
/// this makes. A plain TCP close hands the socket to the kernel and waits for
/// nothing, so this needs no pausable `Cleanup`
/// ([ADR-297](../../../docs/specification/adr/adr-297.md)); a program that
/// wants the close at a named moment writes `close`.
pub struct Connection {
    inner: Socket,
    /// The TLS session where the connection has one (ADR-net-serve-v1 D7): `read`
    /// and `write` carry plaintext through it.
    tls: Option<Session>,
}

/// What a struct that holds one prints for `Debug` (#2238): the handle, not
/// the socket's insides.
impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("net::Connection")
    }
}

impl Drop for Connection {
    /// A TLS connection says `close_notify` where the socket has room for it.
    fn drop(&mut self) {
        if let Some(session) = &mut self.tls {
            session.close(&self.inner);
        }
    }
}

/// Bind `address` and start listening.
///
/// `"127.0.0.1:8080"` — the address is the caller's and this makes no choice
/// about it. Which address a *server* binds when nobody says is
/// [ADR-http-server-v1](../../../docs/specification/adr/adr-http-server-v1.md) D2's, one layer up.
///
/// With `tls:` (ADR-net-serve-v1 D7) every connection it accepts speaks TLS.
pub async fn listen(address: &str, tls: Option<Tls>) -> Result<Listener, IoError> {
    let tls = tls.map(Tls::server).transpose()?;
    let inner = crate::runtime::net_listening(address).map_err(|thrown| thrown.split().0)?;
    Ok(Listener { inner, tls })
}

/// Connect to `address`.
///
/// The thread is given up while the connect is in progress
/// (ADR-net-syscalls-v1 D5). With `tls:` (ADR-net-serve-v1 D7) the handshake runs before this returns, and the
/// address's host is the name the server's certificate must carry.
pub async fn connect(address: &str, tls: Option<Tls>) -> Result<Connection, IoError> {
    let session = tls.map(|tls| tls.client(address)).transpose()?;
    let inner = connected(address, None).await.map_err(plain)?;
    let mut connection = Connection {
        inner,
        tls: session,
    };
    connection.handshake().await?;
    Ok(connection)
}

/// **[`connect`] with a deadline on the whole of it**
/// (ADR-external-waits-v1): the connect and, with `tls:`, the handshake.
/// Running out is [`crate::task::TimedOut`].
pub async fn connect_within(
    address: &str,
    within: crate::time::Duration,
    tls: Option<Tls>,
) -> Result<Connection, ReadFailed> {
    let deadline = Instant::now() + within;
    let session = tls.map(|tls| tls.client(address)).transpose()?;
    let inner = connected(address, Some(deadline)).await?;
    let mut connection = Connection {
        inner,
        tls: session,
    };
    if let Some(session) = &mut connection.tls {
        session
            .handshake_by(&connection.inner, Some(deadline))
            .await?;
    }
    Ok(connection)
}

impl Listener {
    /// The next connection, awaiting one where there is none yet.
    pub async fn accept(&self) -> Result<Connection, IoError> {
        loop {
            match raw::accept(&self.inner)? {
                Some(socket) => return self.connection(socket),
                None => ready(&self.inner, false).await?,
            }
        }
    }

    /// **[`Listener::accept`] with a deadline on this one wait**
    /// (ADR-external-waits-v1); running out is [`crate::task::TimedOut`].
    pub async fn accept_within(
        &self,
        within: crate::time::Duration,
    ) -> Result<Connection, ReadFailed> {
        let deadline = Instant::now() + within;
        loop {
            match raw::accept(&self.inner)? {
                Some(socket) => return Ok(self.connection(socket)?),
                None => by(&self.inner, false, deadline).await?,
            }
        }
    }

    /// An accepted socket, non-blocking, with a TLS session where the listener
    /// has TLS; the handshake is left to the connection's first use.
    fn connection(&self, socket: Socket) -> Result<Connection, IoError> {
        let tls = self.tls.as_ref().map(Session::server).transpose()?;
        Ok(Connection { inner: socket, tls })
    }

    /// The address this is bound to, which is what a caller that asked for port
    /// `0` needs to know.
    pub fn address(&self) -> crate::block::Text {
        match raw::local_address(&self.inner) {
            Ok((at, port)) => crate::runtime::net_address_text(at, port),
            Err(_) => crate::block::Text::new(),
        }
    }
}

impl Connection {
    /// The next bytes the peer sent, awaiting them where there are none yet.
    ///
    /// **Empty means the peer closed**, which is what a read of zero bytes means
    /// on every socket there has ever been and is the one thing a caller has to
    /// know to write a loop.
    pub async fn read(&mut self) -> Result<Bytes, IoError> {
        if let Some(session) = &mut self.tls {
            return match session.read(&self.inner, None).await {
                Ok(read) => Ok(Bytes::from(read)),
                Err(ReadFailed::Io(error)) => Err(error),
                Err(ReadFailed::TimedOut(_)) => {
                    Err(IoError::Other("a connection timed out".into()))
                }
            };
        }
        loop {
            match raw::read(&self.inner, CHUNK)? {
                Some(read) => return Ok(read),
                None => ready(&self.inner, false).await?,
            }
        }
    }

    /// **[`Connection::read`] with a deadline on this one wait**
    /// ([ADR-net-serve-v1](../../../docs/specification/adr/adr-net-serve-v1.md) D13): what a
    /// protocol bounds a read by, `conn.read(within: d)` in Nikaia.
    ///
    /// Bytes already there come back however little time is left; where there
    /// are none, the wait is the same readiness registration as `read`'s with
    /// the time left on it, so the poller's own deadline ends it and no task or
    /// timer is started per read, at any `user-pool`.
    /// Running out is [`crate::task::TimedOut`], and the connection stays open.
    pub async fn read_within(
        &mut self,
        within: crate::time::Duration,
    ) -> Result<Bytes, ReadFailed> {
        let deadline = Instant::now() + within;
        if let Some(session) = &mut self.tls {
            return session
                .read(&self.inner, Some(deadline))
                .await
                .map(Bytes::from);
        }
        loop {
            match raw::read(&self.inner, CHUNK)? {
                Some(read) => return Ok(read),
                None => by(&self.inner, false, deadline).await?,
            }
        }
    }

    /// All of `bytes`, awaiting room where there is none yet.
    ///
    /// **All of them**, because a partial write is not something a caller can
    /// do anything useful with: the loop that would follow one is this loop.
    pub async fn write(&mut self, bytes: impl AsRef<[u8]>) -> Result<(), IoError> {
        // `impl AsRef<[u8]>` for `fs::write`'s reason, and the ledger writes
        // `?` beside it for the same one: a caller hands this a `Bytes`, a
        // `ref String` or a buffer, and naming one of them would refuse a
        // correct program.
        let bytes = bytes.as_ref();
        if let Some(session) = &mut self.tls {
            return session.write(&self.inner, bytes).await;
        }
        let mut at = 0;
        while at < bytes.len() {
            match raw::write(&self.inner, bytes, at as i64)? {
                Some(0) => return Err(IoError::Other("a connection closed while writing".into())),
                Some(written) => at += written as usize,
                None => ready(&self.inner, true).await?,
            }
        }
        Ok(())
    }

    /// **[`Connection::write`] with a deadline on the whole write**
    /// (ADR-external-waits-v1). Running out is [`crate::task::TimedOut`] and
    /// **closes the connection**: how much of `bytes` the peer got is not
    /// known, so nothing more can be said on it.
    pub async fn write_within(
        &mut self,
        bytes: impl AsRef<[u8]>,
        within: crate::time::Duration,
    ) -> Result<(), ReadFailed> {
        let deadline = Instant::now() + within;
        let bytes = bytes.as_ref();
        let written = match &mut self.tls {
            Some(session) => session.write_by(&self.inner, bytes, Some(deadline)).await,
            None => self.write_plain_by(bytes, deadline).await,
        };
        if let Err(ReadFailed::TimedOut(_)) = &written {
            let _ = raw::shutdown(&self.inner, true, true);
        }
        written
    }

    async fn write_plain_by(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), ReadFailed> {
        let mut at = 0;
        while at < bytes.len() {
            match raw::write(&self.inner, bytes, at as i64)? {
                Some(0) => {
                    return Err(IoError::Other("a connection closed while writing".into()).into());
                }
                Some(written) => at += written as usize,
                None => by(&self.inner, true, deadline).await?,
            }
        }
        Ok(())
    }

    /// **The TLS handshake, where the connection has TLS and has not had it**
    /// (ADR-net-serve-v1 D7); nothing on a plain one. `read` and `write` run it too.
    pub async fn handshake(&mut self) -> Result<(), IoError> {
        match &mut self.tls {
            Some(session) => session.handshake(&self.inner).await,
            None => Ok(()),
        }
    }

    /// Who is on the other end.
    pub fn peer(&self) -> crate::block::Text {
        match raw::peer_address(&self.inner) {
            Ok((at, port)) => crate::runtime::net_address_text(at, port),
            Err(_) => crate::block::Text::new(),
        }
    }

    /// **Who is on the other end, as an address and a port**: read from the
    /// platform's `sockaddr` straight into [`IpAddr`] (ADR-net-syscalls-v1
    /// D2). Where the system names no peer it is `0.0.0.0` and port 0, as
    /// `peer` is empty. The port is an `i64`, a program's number (Part I 2.2
    /// has no `u16`).
    pub fn peer_addr(&self) -> (IpAddr, i64) {
        raw::peer_address(&self.inner).unwrap_or((IpAddr::V4([0; 4]), 0))
    }

    /// Close it now rather than when it is dropped.
    pub fn close(self) {}
}

/// **`std::net`'s IP address** ([ADR-ip-address-v1](../../../docs/specification/adr/adr-ip-address-v1.md)
/// D1, D2): the Nikaia `enum` of `runtime/ip_address.nika`, with its parser,
/// mask and text form there.
pub use crate::runtime::IpAddr;

/// A hole of an `f"…"` writes what `to_text` does (D2), which the Nikaia
/// side decides.
impl std::fmt::Display for IpAddr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_text())
    }
}

/// **A connection read as a byte stream** (#3431, decision B′, owner
/// 2026-12-07): what a `@stream` grammar entry walks in a task, awaiting each
/// refill where `io::Stream` blocks on it. It is its own type beside
/// [`crate::io::Stream`], so a walk over standard input or a file stays
/// blocking and costs what it did.
///
/// A TLS session hands over whole records of plaintext; what does not fit the
/// engine's buffer is **held**, and the next read hands it over first, so no
/// byte is lost between reads.
pub struct Stream {
    connection: Connection,
    held: Vec<u8>,
    at: usize,
}

impl std::fmt::Debug for Stream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("net::Stream")
    }
}

impl Stream {
    /// The connection, read as a stream from the next byte its peer sends.
    pub fn of(conn: Connection) -> Stream {
        Stream {
            connection: conn,
            held: Vec::new(),
            at: 0,
        }
    }

    /// Bytes into `into`, the next the peer sent, awaiting them where there
    /// are none yet; how many, `0` where the peer closed.
    pub async fn read(&mut self, into: &mut [u8]) -> Result<i64, IoError> {
        let n = self.refill(into).await?;
        Ok(i64::try_from(n).unwrap_or(i64::MAX))
    }

    /// **[`Stream::read`] with a deadline on this one wait**
    /// (ADR-external-waits-v1). Bytes held or already there come back however
    /// little time is left; running out is [`crate::task::TimedOut`], and the
    /// stream stays open.
    pub async fn read_within(
        &mut self,
        into: &mut [u8],
        within: crate::time::Duration,
    ) -> Result<i64, ReadFailed> {
        let deadline = Instant::now() + within;
        if into.is_empty() {
            return Ok(0);
        }
        if self.at >= self.held.len() {
            if let Some(session) = &mut self.connection.tls {
                self.held = session.read(&self.connection.inner, Some(deadline)).await?;
                self.at = 0;
            } else {
                loop {
                    match raw::read_into(&self.connection.inner, into)? {
                        Some(read) => return Ok(i64::try_from(read).unwrap_or(i64::MAX)),
                        None => by(&self.connection.inner, false, deadline).await?,
                    }
                }
            }
        }
        let n = self.hand_over(into);
        Ok(i64::try_from(n).unwrap_or(i64::MAX))
    }

    async fn refill(&mut self, into: &mut [u8]) -> Result<usize, IoError> {
        if into.is_empty() {
            return Ok(0);
        }
        if self.at < self.held.len() {
            return Ok(self.hand_over(into));
        }
        if let Some(session) = &mut self.connection.tls {
            self.held = match session.read(&self.connection.inner, None).await {
                Ok(read) => read,
                Err(ReadFailed::Io(error)) => return Err(error),
                Err(ReadFailed::TimedOut(_)) => {
                    return Err(IoError::Other("a connection timed out".into()));
                }
            };
            self.at = 0;
            return Ok(self.hand_over(into));
        }
        loop {
            match raw::read_into(&self.connection.inner, into)? {
                Some(read) => return Ok(read),
                None => ready(&self.connection.inner, false).await?,
            }
        }
    }

    /// What is held, as much as fits `into`.
    fn hand_over(&mut self, into: &mut [u8]) -> usize {
        let n = into.len().min(self.held.len() - self.at);
        into[..n].copy_from_slice(&self.held[self.at..self.at + n]);
        self.at += n;
        if self.at == self.held.len() {
            self.held.clear();
            self.at = 0;
        }
        n
    }
}

/// The platform read a `@stream` grammar entry's walk awaits
/// (`parse_<rule>_reader_each_async`, ADR-platform-layer-v1): the engine sees
/// a failed read as an `std::io::Error`, and reports it as the walk's
/// `grammar::ParseError`.
impl winnow_grammar::rt::AsyncRefill for Stream {
    async fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.refill(buf)
            .await
            .map_err(|error| std::io::Error::other(error.to_string()))
    }
}

/// The same read for the parser runtime written in Nikaia (`walks.nika`'s
/// `refill`, ADR-platform-layer-v1). It is here because a build without
/// `async-io` has no [`Stream`].
impl crate::parser_runtime::AsyncSource for Stream {
    async fn read(
        &mut self,
        into: &mut crate::block::List<u8>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        Ok(Stream::read(self, into).await?)
    }
}

/// **Accept connections at `address` and run `handler` on each, in a task of
/// its own** ([ADR-net-serve-v1](../../../docs/specification/adr/adr-net-serve-v1.md) D8): the
/// one place a protocol accepts, and `http` is one of its users. It is
/// `listen` followed by [`Listener::serve`] (D10).
///
/// One thread runs every connection at `user-pool = 1`, each giving the
/// thread up where it waits; [`serve_on_pool`] is the same at `yes`, which the
/// emitter writes there, as `spawn` is two functions for the same reason. A
/// handler that panics ends its own task (D4), and one that throws ends its
/// connection with the error said on standard error: neither ends the server.
///
/// **A descriptor ceiling pauses the accepting and never ends it** (D3): the
/// system's queue holds the next connection until one closes.
pub async fn serve(address: &str, handler: Handler, tls: Option<Tls>) -> Result<(), IoError> {
    listen(address, tls).await?.serve(handler, 0).await
}

/// [`serve`] where tasks run on threads (a `user-pool` above 1): the
/// handler and its futures cross one.
pub async fn serve_on_pool(
    address: &str,
    handler: PoolHandler,
    tls: Option<Tls>,
) -> Result<(), IoError> {
    listen(address, tls).await?.serve_on_pool(handler, 0).await
}

impl Listener {
    /// **[`serve`] on a listener already bound** (ADR-net-serve-v1 D11): a program that
    /// must know the address before it serves - port `0`, the line a server
    /// prints - binds first and serves this.
    ///
    /// `connections` (D5, a test's tool) counts accepted connections: after
    /// that many it accepts no more and returns once they have all finished;
    /// `0` serves until the program ends.
    pub async fn serve(&self, handler: Handler, connections: i64) -> Result<(), IoError> {
        let mut started = Vec::new();
        while connections <= 0 || (started.len() as i64) < connections {
            let Some(connection) = accepted(self).await? else {
                continue;
            };
            let handler = handler.clone();
            // **Started as a `spawn` is**, so a panic is caught at the task's
            // edge and ends this connection alone (D4).
            let task = crate::task::TaskHandle::start(async move {
                if let Some(connection) = shaken(connection).await {
                    said(handler(connection).await)
                }
            });
            // Only a counted server waits for its connections; one that serves
            // until the program ends keeps no handle.
            if connections > 0 {
                started.push(task);
            }
        }
        finished(started).await;
        Ok(())
    }

    /// [`Listener::serve`] where tasks run on threads (a `user-pool` above 1).
    pub async fn serve_on_pool(
        &self,
        handler: PoolHandler,
        connections: i64,
    ) -> Result<(), IoError> {
        let mut started = Vec::new();
        while connections <= 0 || (started.len() as i64) < connections {
            let Some(connection) = accepted(self).await? else {
                continue;
            };
            let handler = handler.clone();
            let task = crate::task::TaskHandle::start_on_pool(async move {
                if let Some(connection) = shaken(connection).await {
                    said(handler(connection).await)
                }
            });
            if connections > 0 {
                started.push(task);
            }
        }
        finished(started).await;
        Ok(())
    }
}

/// **Every counted connection has ended**, one that panicked too: its panic
/// was its own (D4), so what `join` says of it is not this call's to throw.
async fn finished(started: Vec<crate::task::TaskHandle<()>>) {
    for task in started {
        let _ = task.join().await;
    }
}

/// What a handler ends with: nothing, or what it threw - the shape the emitter
/// writes for a kept `fn(net::Connection) throws`.
pub type Outcome = Result<(), Box<dyn std::error::Error>>;

/// **What `read(within:)` fails with** (ADR-net-serve-v1 D13): [`crate::io::ReadFailed`],
/// which standard input's timed reads share without sockets (#3828).
pub use crate::io::ReadFailed;

/// [`serve`]'s handler at `user-pool = 1`.
pub type Handler = crate::func::Kept<dyn Fn(Connection) -> crate::func::Boxed<Outcome>>;

/// [`serve_on_pool`]'s handler, which crosses threads.
pub type PoolHandler =
    crate::func::Kept<dyn Fn(Connection) -> crate::func::SendBoxed<Outcome> + Send + Sync>;

/// **A handler that threw ends its connection**, and the error is said on
/// standard error; the server goes on.
fn said(outcome: Outcome) {
    if let Err(error) = outcome {
        eprintln!("net::serve: a connection ended with an error: {error}");
    }
}

/// **A connection past its TLS handshake**, run in the connection's own task
/// before the handler (ADR-net-serve-v1 D7). A failed handshake closes the connection
/// and is said on standard error, as a handler's error is; the server goes on.
async fn shaken(mut connection: Connection) -> Option<Connection> {
    match connection.handshake().await {
        Ok(()) => Some(connection),
        Err(error) => {
            eprintln!("net::serve: a TLS handshake failed: {error}");
            None
        }
    }
}

/// The next connection, or `None` after a pause where the process is out of
/// descriptors (ADR-net-serve-v1 D10): the connection waits in the system's queue, and
/// the server does not end for it.
async fn accepted(listener: &Listener) -> Result<Option<Connection>, IoError> {
    loop {
        // The call `net::raw::accept` makes, with the platform's error kept,
        // since running out of descriptors is told apart here.
        match sockets::accept(&listener.inner) {
            Ok(Some(socket)) => return listener.connection(socket).map(Some),
            Ok(None) => ready(&listener.inner, false).await?,
            Err(error) if out_of_descriptors(&error) => {
                crate::time::sleep(crate::time::Duration::from_millis(10)).await;
                return Ok(None);
            }
            Err(error) => return Err(IoError::of(error, "accept")),
        }
    }
}

/// `EMFILE` or `ENFILE`: the process's or the system's descriptors are used up.
fn out_of_descriptors(error: &std::io::Error) -> bool {
    matches!(error.raw_os_error(), Some(24 | 23))
}

/// Give the thread up until the socket is ready or `deadline` passes, which
/// is [`crate::task::TimedOut`].
async fn by(socket: &Socket, writable: bool, deadline: Instant) -> Result<(), ReadFailed> {
    if raw::ready(socket, writable, Some(deadline)).await? {
        Ok(())
    } else {
        Err(ReadFailed::TimedOut(crate::task::TimedOut))
    }
}

/// Give the thread up until the socket is ready.
async fn ready(socket: &Socket, writable: bool) -> Result<(), IoError> {
    raw::ready(socket, writable, None).await.map(|_| ())
}

/// **A connected socket**, from `src/runtime/net.nika` (ADR-net-syscalls-v1
/// D5); `deadline` passing first is [`crate::task::TimedOut`].
async fn connected(address: &str, deadline: Option<Instant>) -> Result<Socket, ReadFailed> {
    match crate::runtime::net_connected(address, deadline)
        .await
        .map_err(|thrown| thrown.split().0)?
    {
        Some(socket) => Ok(socket),
        None => Err(ReadFailed::TimedOut(crate::task::TimedOut)),
    }
}

/// A [`ReadFailed`] where no deadline was set, which is never a timeout.
fn plain(failed: ReadFailed) -> IoError {
    match failed {
        ReadFailed::Io(error) => error,
        ReadFailed::TimedOut(_) => IoError::Other("a connection timed out".into()),
    }
}

/// **One system call per primitive** ([ADR-net-syscalls-v1](../../../docs/specification/adr/adr-net-syscalls-v1.md)
/// D1-D4): `src/net_raw.rs`, there in a build without `async-io` too.
#[path = "net_raw.rs"]
pub mod raw;
