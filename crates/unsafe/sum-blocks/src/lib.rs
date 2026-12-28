//! **A list of `i64` summed a block at a time**, up to the first block whose
//! sum could leave the type
//! ([ADR-checked-sum-blocks-v1](../../../docs/specification/adr/adr-checked-sum-blocks-v1.md)
//! D1, D5).
//!
//! The caller is `nikaia-std`'s `num::sum_blocks`, which the compiler writes
//! into a loop that only adds the elements of a list. What this leaves over,
//! a block it cannot vouch for or the last elements, the program's own loop
//! adds with its check, so an overflow ends the task where it always did.
//!
//! The `unsafe` is the read of two elements into one register. Every
//! `unsafe` here, and the argument for it, is listed in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]
#![cfg(target_arch = "x86_64")]

use core::arch::x86_64::{
    __m128i, _mm_add_epi64, _mm_cvtsi128_si64, _mm_loadu_si128, _mm_or_si128, _mm_set1_epi64x,
    _mm_setzero_si128, _mm_unpackhi_epi64,
};

/// The elements one turn adds: eight registers of two.
const TURN: usize = 16;

/// The turns of one block, so a block is at most 256 elements (D1).
const TURNS: usize = 16;

/// Before a block the sum lies in `-ROOM..ROOM` (D1).
const ROOM: i64 = 1 << 62;

/// An element of a block of both signs lies in `-SMALL..SMALL`, one of a
/// block without negative numbers in `0..2 * SMALL` (D1).
const SMALL: i64 = 1 << 53;

/// `before` and the elements at the front of `of`, added a block at a time as
/// long as no partial sum of a block can leave the type (D1), and how many
/// elements that was. The count is a multiple of 16, or 0.
///
/// A block is 256 elements, the last one fewer. Blocks are tested for having
/// no negative number and no large one, which is cheaper, until a negative
/// number shows, in the first turn or later; from there on for both signs.
#[inline(never)]
pub fn sum_blocks(of: &[i64], before: i64) -> (i64, usize) {
    let (turns, _) = of.as_chunks::<TURN>();
    let mut sum = before;
    let mut added = 0;
    let mut signed = turns
        .first()
        .is_some_and(|turn| turn.iter().fold(0, |seen, x| seen | x) < 0);
    for block in turns.chunks(TURNS) {
        if !(-ROOM..ROOM).contains(&sum) {
            break;
        }
        let (mut all, mut seen) = if signed {
            block_sum::<true>(block)
        } else {
            block_sum::<false>(block)
        };
        if !signed && seen < 0 {
            signed = true;
            (all, seen) = block_sum::<true>(block);
        }
        if !(0..2 * SMALL).contains(&seen) {
            break;
        }
        // D1's bound says this stays in the type; `wrapping` leaves no panic.
        sum = sum.wrapping_add(all);
        added += block.len() * TURN;
    }
    (sum, added)
}

/// The sum of a block, wrapping, and the `or` of all its elements, each with
/// `2^53` added to it first where `SIGNED`. The elements are small, and the
/// sum is exact, where that `or` lies in `0..2^54`: its ten highest bits are 0
/// only where each element's are.
#[inline(always)]
fn block_sum<const SIGNED: bool>(block: &[[i64; TURN]]) -> (i64, i64) {
    // SAFETY: SSE2 is part of every x86-64 target; the intrinsics touch no
    // memory.
    let (zero, bias) = unsafe { (_mm_setzero_si128(), _mm_set1_epi64x(SMALL)) };
    let mut sums = [zero; 4];
    let mut seen = [zero; 2];
    for turn in block {
        let (pairs, _) = turn.as_chunks::<2>();
        for (i, pair) in pairs.iter().enumerate() {
            // SAFETY: `pair` is 16 readable bytes, and the load takes any
            // alignment.
            let two: __m128i = unsafe { _mm_loadu_si128(core::ptr::from_ref(pair).cast()) };
            // SAFETY: SSE2 as above; no memory is touched.
            unsafe {
                sums[i % 4] = _mm_add_epi64(sums[i % 4], two);
                let tested = if SIGNED {
                    _mm_add_epi64(two, bias)
                } else {
                    two
                };
                seen[i % 2] = _mm_or_si128(seen[i % 2], tested);
            }
        }
    }
    // SAFETY: SSE2 as above; no memory is touched.
    unsafe {
        let all = _mm_add_epi64(
            _mm_add_epi64(sums[0], sums[1]),
            _mm_add_epi64(sums[2], sums[3]),
        );
        let any = _mm_or_si128(seen[0], seen[1]);
        (
            _mm_cvtsi128_si64(_mm_add_epi64(all, _mm_unpackhi_epi64(all, all))),
            _mm_cvtsi128_si64(_mm_or_si128(any, _mm_unpackhi_epi64(any, any))),
        )
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::{ROOM, SMALL, sum_blocks};
    use std::vec;
    use std::vec::Vec;

    /// What `sum_blocks` answers is the exact sum of the elements it says.
    fn exact(of: &[i64], before: i64) -> usize {
        let (sum, added) = sum_blocks(of, before);
        assert!(added <= of.len() && added % 16 == 0);
        let wide: i128 = of[..added].iter().map(|&x| i128::from(x)).sum();
        assert_eq!(i128::from(sum), i128::from(before) + wide);
        added
    }

    /// Every length around a turn and a block, without and with negatives.
    #[test]
    fn every_whole_turn_is_added() {
        for n in [0, 1, 15, 16, 17, 31, 32, 100, 255, 256, 257, 511, 512, 1000] {
            let up: Vec<i64> = (0..n).collect();
            let both: Vec<i64> = up.iter().map(|x| x * 7 - 900).collect();
            let turns = n as usize / 16 * 16;
            assert_eq!(exact(&up, 3), turns);
            assert_eq!(exact(&both, -3), turns);
        }
    }

    /// The limits of an element, at every place of the second block.
    #[test]
    fn a_block_with_a_large_element_is_left() {
        for at in 256..512 {
            for (large, others, taken) in [
                (-SMALL, 1, 768),
                (-SMALL - 1, 1, 256),
                (SMALL - 1, -1, 768),
                (SMALL, -1, 256),
                (2 * SMALL - 1, 1, 768),
                (2 * SMALL, 1, 256),
                (i64::MAX, 0, 256),
                (i64::MIN, 0, 256),
            ] {
                let mut of = vec![others; 768];
                of[at] = large;
                assert_eq!(exact(&of, 0), taken, "{large} at {at}");
            }
        }
    }

    /// The limits of the sum before a block.
    #[test]
    fn a_sum_without_room_adds_nothing() {
        let most = vec![2 * SMALL - 1; 256];
        let least = vec![-SMALL; 256];
        assert_eq!(exact(&most, ROOM - 1), 256);
        assert_eq!(exact(&least, -ROOM), 256);
        assert_eq!(exact(&most, ROOM), 0);
        assert_eq!(exact(&least, -ROOM - 1), 0);
        assert_eq!(exact(&least, i64::MIN), 0);
        // The first block takes the sum out of the room of the second.
        assert_eq!(exact(&vec![1 << 53; 1024], ROOM - 1), 256);
    }
}
