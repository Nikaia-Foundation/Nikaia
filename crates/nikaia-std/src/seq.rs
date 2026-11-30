//! **What is left of `std`'s sequence steps in the language below**
//! (ADR-chain-loop-v1 D6, D7, #2927).
//!
//! A chain is the loop the compiler writes, and a kept chain the state it
//! writes, a chain whose lambda pauses included (ADR-233 D1); a `par_iter`
//! step whose lambda pauses is such a state over [`crate::par::fanned`]
//! (ADR-async-v7 D25). The eager entries with a pausing lambda (a list's
//! `map`, `sort_by_key`, `or_insert_with`, `and_modify`) are a function the
//! compiler declares where they are called (ADR-233 D2). What remains here
//! is [`Join`], the `join` of a sequence the compiler writes no loop for.

/// **`Seq::join` over a sequence that does not pause**: every item written one
/// after another with this text between them.
///
/// The language below's own `join` is a slice's, so a `map` or a `chars()`
/// had none and the call was `rustc`'s error about a file nobody wrote
/// ([ADR-235](../../../docs/specification/adr/adr-235.md) §3). In the prelude
/// under no name, so it is in scope and names nothing.
pub trait Join {
    /// The items, written with `separator` between them.
    fn join(self, separator: &str) -> crate::block::Text;
}

impl<I: Iterator> Join for I
where
    I::Item: std::fmt::Display,
{
    fn join(self, separator: &str) -> crate::block::Text {
        let mut out = crate::block::Text::new();
        for (at, item) in self.enumerate() {
            if at > 0 {
                out.push_str(separator);
            }
            out.push_str(&item.to_string());
        }
        out
    }
}
