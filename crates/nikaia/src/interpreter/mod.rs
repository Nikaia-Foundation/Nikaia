#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/interpreter/mod.rs
//
// **The Stage 0 interpreter is Nikaia** (ADR-294, #125):
// `nikaia-compiler/src/interpreter.nika` walks `main` and hands back what it
// would say. What stays here is the printing, and the two texts a Nikaia module
// cannot write - a node's `Debug` and an `f"…"`'s format string.
use crate::parser::Parsed;
use nikaia_std::parsing::InternerContext;

pub struct Interpreter {
    /// Identifiers in the AST are interned handles; the interner turns them
    /// back into text.
    interner: InternerContext,
}

impl Interpreter {
    pub fn new(interner: InternerContext) -> Self {
        Self { interner }
    }

    pub fn run(&self, parsed: &Parsed) {
        let lines = nikaia_compiler::interpreter::run(
            &parsed.program.items,
            &self.interner,
            &mut |expr| format!("{expr:?}"),
            &mut |parts| crate::emit::format_of(parts),
        );
        for line in lines {
            println!("{line}");
        }
    }
}
