// crates/nikaia/src/testing.rs
//
// **The test facade** (#4182, ADR-294 D21): every internal name the Rust
// tests in `crates/nikaia/tests` reach, re-exported under the module path it
// has today. A test writes `nikaia::testing::check::Finding`, never
// `nikaia::check::Finding`; when a block moves a name into Nikaia, it changes
// the line here, not the test files. Only names a test uses belong here.

pub mod assets {
    pub use crate::assets::{Allowlist, Reads};
}

pub mod ast {
    pub use crate::ast::{
        Block, Expr, FIRST_BUILT, FPart, Item, LONGEST_SOURCE, MatchPattern, Span, Stmt, id_of,
        int_literal,
    };
}

pub mod bounds {
    pub use crate::bounds::{BoundsChecks, OverflowChecks};
}

pub mod bounds_report {
    pub use crate::bounds_report::report;
}

pub mod check {
    pub use crate::check::{
        Checked, CodeOps, Finding, HULLS, Kept, Label, MethodCalls, MultiLock, Newly, Severity,
        check, check_against, check_program, common_integer, propagation_against, unrolling_report,
        value_node,
    };
}

pub mod comptime_run {
    pub use crate::comptime_run::{Bounds, defaults_compiled_in};
}

pub mod contracts {
    pub use crate::contracts::{
        FnContract, INFERENCE, Ledger, LedgerOps, Lock, Provenance, STD, Signature, Sync,
        TypeContract,
    };
    pub use nikaia_compiler::contracts_core::{contracts_arguments, contracts_sync_from};
    pub use nikaia_compiler::ledger::signature_of;

    pub mod order {
        pub use crate::ledger_columns::{
            order_accounted as accounted, order_operation as operation,
        };
        pub use nikaia_compiler::order::{Accounted, verdict};
    }

    pub mod send {
        pub use crate::contracts::send::{Crossing, Destination, crossing, held_across_a_pause};
    }

    pub mod sharing {
        pub use crate::ledger_columns::{
            sharing_analyse as analyse, sharing_analyse_program as analyse_program,
            sharing_report as report,
        };
        pub use nikaia_compiler::sharing::{Decision, Fallback, every_fallback};
        pub use nikaia_compiler::ty::Count;
    }

    pub mod sync {
        pub use crate::ledger_columns::{sync_check as check, sync_infer as infer};
        pub use nikaia_compiler::sync::Violation;
    }

    pub mod tether {
        pub use crate::ledger_columns::KEEP_RESULT as RESULT;
        pub use crate::ledger_columns::tether_check as check;
        pub use nikaia_compiler::ty::{Held, State};

        /// What the tether analysis says of a unit, against `std`'s ledger.
        pub fn report(parsed: &crate::parser::Parsed, ledger: &crate::contracts::Ledger) -> String {
            crate::ledger_columns::tether_report(parsed, ledger, crate::contracts::std_ledger())
                .as_str()
                .to_owned()
        }
    }

    pub mod touch {
        pub use nikaia_compiler::ty::Touch;

        /// Whether the compiler knows what a touch's resource *is* (ADR-292
        /// D3), as a method for the Rust tests: `tools/touch.nika`'s answer.
        pub trait TouchOps {
            fn kind_is_known(&self) -> bool;
        }

        impl TouchOps for Touch {
            fn kind_is_known(&self) -> bool {
                nikaia_compiler::touch::touch_kind_is_known(self)
            }
        }
    }

    pub mod trust {
        pub use crate::contracts::trust::{Trust, UNRESOLVED, Wrote, analyse, render};
    }

    pub mod ty {
        pub use nikaia_compiler::ty::{Ty, bind};
        pub use nikaia_compiler::ty::{a_named_ty, parse};
    }
}

pub mod describe {
    pub use crate::describe::draft;
}

pub mod diagnostics {
    pub use crate::diagnostics::{
        Diagnostic, refused_finding, render, render_finding, translate, translate_units,
    };
}

pub mod emit {
    pub use crate::emit::{
        Build, Lowered, RUST_FLOOR, Target, emit_program, emit_program_reading,
        emit_program_with_trust, escaped, host_target,
    };

    pub mod template {
        pub use crate::emit::template::{Position, Segment, literal_length, split};
    }
}

pub mod fixed {
    pub use crate::fixed::HASHED_FROM;
}

pub mod fmt {
    pub use crate::fmt::format;
}

pub mod fold_bound {
    pub use crate::fold_bound::{Extent, LENGTH_BOUND, least_width, most_steps};
}

pub mod foreign {
    pub use crate::foreign::check;
}

pub mod grammar_run {
    pub use crate::grammar_run::decode;
}

pub mod manifest {
    pub use crate::manifest::Manifest;
}

pub mod modules {
    pub use crate::modules::{Dependency, Program};
}

pub mod parser {
    pub use crate::parser::{
        Parsed, RESERVED_WORDS, fits, parse_expression, parse_expression_from, parse_to_ast,
    };
}

pub mod project {
    pub use crate::project::{
        Around, Project, Settings, check, foreign_library, foreign_of, lower, optimizations,
        packages_of, proven_checks, read_file, skip_free_at_exit,
    };
}

pub mod prove {
    pub use crate::prove::{Held, claim_runs, second_queries};
}

pub mod specbook {
    pub use crate::specbook::{Stage, reading, report, specification_dir, verdicts};
}

pub mod sysroot {
    pub use crate::sysroot::{
        Codegen, Package, Sysroot, lower_compiler, lower_compiler_at, lower_compiler_files,
        lower_compiler_files_on, lower_std_module, lowered_path, tools_build, tools_lowered_path,
    };
}

pub mod views {
    pub use crate::views::check;
}

pub use crate::compiler_identity;
