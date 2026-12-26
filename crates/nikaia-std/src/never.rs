//! **The value a `never` stands for where Rust's `!` cannot**
//! ([ADR-never-v1](../../../docs/specification/adr/adr-never-v1.md)).
//!
//! Rust accepts `!` only as a function's result, not inside another type -
//! the `Result` of a function that `throws`, the result of a function type
//! (`impl Fn(String) -> …`) - so a `never` is this type, of which no value
//! exists, in every position alike. A call is followed by [`Never::absurd`],
//! which is `!` and so stands wherever a jump does.
//!
//! Its one field is private on purpose: outside this module rustc does not
//! see that it has no value, so it does not call the code after such a call
//! unreachable, as it does after a call that hands back
//! `std::convert::Infallible`, where the `match` with no arms that turns it
//! into a jump is the code it calls unreachable.

/// What a `never` hands back where Rust's `!` cannot stand.
pub struct Never(std::convert::Infallible);

impl Never {
    /// The jump this value never is: `!`, which fits every type.
    pub fn absurd(self) -> ! {
        match self.0 {}
    }
}
