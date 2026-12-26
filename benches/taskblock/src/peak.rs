//! The peak of bytes an allocator holds, counted only with the `peak`
//! feature: without it every function here is empty, so the counted build
//! does no work for it.

#![allow(dead_code)]

use std::cell::Cell;

thread_local! {
    static NOW: Cell<usize> = const { Cell::new(0) };
    static MOST: Cell<usize> = const { Cell::new(0) };
}

/// The allocator holds `bytes` now.
#[inline(always)]
pub fn note(bytes: usize) {
    #[cfg(feature = "peak")]
    MOST.with(|m| m.set(m.get().max(bytes)));
    let _ = bytes;
}

/// The allocator holds `bytes` more.
#[inline(always)]
pub fn add(bytes: usize) {
    #[cfg(feature = "peak")]
    NOW.with(|n| {
        n.set(n.get() + bytes);
        note(n.get());
    });
    let _ = bytes;
}

/// The allocator holds `bytes` less.
#[inline(always)]
pub fn sub(bytes: usize) {
    #[cfg(feature = "peak")]
    NOW.with(|n| n.set(n.get().saturating_sub(bytes)));
    let _ = bytes;
}

/// Print the peak on standard error, with the feature.
pub fn report() {
    #[cfg(feature = "peak")]
    eprintln!("peak {}", MOST.with(Cell::get));
}
