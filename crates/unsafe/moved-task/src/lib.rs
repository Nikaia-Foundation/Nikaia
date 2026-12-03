//! **A pausing task that shares nothing, handed over to the pool as a
//! whole** (#1232, ADR-218 D1).
//!
//! A pausing task of a Nikaia group is polled on its group's thread
//! (ADR-328 D10): it may borrow the main line's values and share
//! plain-counted ones (ADR-037 D7) with its siblings, since nothing else
//! touches them at the same time. A task the checker proved to share
//! nothing (it borrows nothing, and every holder of each plain-counted value
//! it holds is inside it) may instead be polled on any thread of the pool,
//! one thread at a time. Rust judges that by type, not by program: such a
//! future is `!Send` (an `Rc` in it), so the move is licensed here, on the
//! checker's proof, by the one `unsafe` operation [`hand_over`].
//!
//! The rest is the hand-over itself: who may poll the task's future (the
//! holder of its one [`Runnable`]), how a wake-up from any thread schedules
//! it again, how its value reaches the group ([`Join`]), and how the group
//! cancels it. `tests/loom.rs` checks that in every interleaving.
//!
//! Every `unsafe` in this crate, and the argument for it, is listed in
//! `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]

// In the `cfg(loom)` build the crate is empty: `tests/loom.rs` compiles these
// same files against Loom, which only a test may name (a dev-dependency).
#[cfg(not(loom))]
pub mod run;
#[cfg(not(loom))]
mod sync;
#[cfg(not(loom))]
mod task;

#[cfg(not(loom))]
pub use task::{Cancelled, Join, Runnable, hand_over};
