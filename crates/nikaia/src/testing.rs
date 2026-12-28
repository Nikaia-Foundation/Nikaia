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
        Checked, Kept, Newly, PackageFacts, check, check_against, check_against_in, check_program,
        propagation_against,
    };
    pub use nikaia_compiler::check_state::{
        CheckFinding as Finding, CheckLabel as Label, CheckMethodCalls as MethodCalls,
        CheckSeverity as Severity,
    };
    pub use nikaia_compiler::check_walked::CheckMultiLock as MultiLock;

    pub const HULLS: [&str; 3] = ["Shared", "SharedMut", "Locked"];

    /// The id a fact about a value is kept under.
    pub fn value_node(expr: &crate::ast::Expr) -> i64 {
        crate::ast::id_of(expr) as i64
    }

    /// The lossless common type of two integer types.
    pub fn common_integer(a: &str, b: &str) -> Option<&'static str> {
        nikaia_compiler::check_widen::common_integer(a, b).map(|common| lasting(&common))
    }

    /// A finding's code as the tests compare it, past the finding.
    pub trait CodeOps {
        fn code_str(&self) -> &'static str;
    }

    impl CodeOps for Finding {
        fn code_str(&self) -> &'static str {
            lasting(&self.code)
        }
    }

    fn lasting(text: &str) -> &'static str {
        Box::leak(Box::<str>::from(text))
    }
}

pub mod comptime_run {
    pub use crate::comptime_run::{Bounds, defaults_compiled_in};
}

pub mod contracts {
    pub use crate::build_state::STD;
    pub use crate::contracts::infer_package_parallel;
    pub use crate::ledger_columns::LEDGER_INFERENCE as INFERENCE;
    pub use nikaia_compiler::contracts_core::{contracts_arguments, contracts_sync_from};
    pub use nikaia_compiler::ledger::signature_of;
    pub use nikaia_compiler::ty::{
        FnContract, Ledger, Lock, Provenance, Signature, Sync, TypeContract,
    };

    pub mod order {
        pub use crate::ledger_columns::{
            order_accounted as accounted, order_operation as operation,
        };
        pub use nikaia_compiler::order::{Accounted, verdict};
    }

    pub mod send {
        pub use nikaia_compiler::threads::{Crossing, Going as Destination};
        use nikaia_std::block::names::{String, Vec};

        /// Whether a value of this type may cross into `into` (ADR-024):
        /// `threads.nika`'s `crossing`, through the two ledgers.
        pub fn crossing(
            ty: &nikaia_compiler::ty::Ty,
            own: &nikaia_compiler::ty::Ledger,
            library: &nikaia_compiler::ty::Ledger,
            into: Destination,
        ) -> Crossing {
            nikaia_compiler::threads::crossing(
                ty,
                &nikaia_compiler::threads::Walking { own, library, into },
            )
        }

        /// The names bound before a pause and named after it:
        /// `threads.nika`'s `held_across_a_pause`, at the tests' offsets.
        pub fn held_across_a_pause(
            bound: &[(String, usize)],
            pauses: &[usize],
            named: &std::collections::BTreeMap<String, usize>,
        ) -> std::collections::BTreeSet<String> {
            let bound: Vec<(String, i64)> = bound
                .iter()
                .map(|(name, at)| (name.clone(), *at as i64))
                .collect();
            let pauses: Vec<i64> = pauses.iter().map(|at| *at as i64).collect();
            let named = named
                .iter()
                .map(|(name, at)| (name.clone(), *at as i64))
                .collect();
            nikaia_compiler::threads::held_across_a_pause(&bound, &pauses, &named)
        }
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
        pub use crate::ledger_columns::sync_infer as infer;
        pub use nikaia_compiler::sync::Violation;

        /// What `sync_check` says of a unit by its syntax alone.
        pub fn check(
            parsed: &crate::parser::Parsed,
            own: &nikaia_compiler::ty::Ledger,
            library: &nikaia_compiler::ty::Ledger,
        ) -> nikaia_std::block::List<Violation> {
            crate::ledger_columns::sync_check(
                parsed,
                own,
                library,
                &std::collections::BTreeMap::new(),
            )
        }
    }

    pub mod tether {
        pub use crate::ledger_columns::KEEP_RESULT as RESULT;
        pub use crate::ledger_columns::tether_check as check;
        pub use nikaia_compiler::ty::{Held, State};

        /// What the tether analysis says of a unit, against `std`'s ledger.
        pub fn report(
            parsed: &crate::parser::Parsed,
            ledger: &nikaia_compiler::ty::Ledger,
        ) -> String {
            crate::ledger_columns::tether_report(parsed, ledger, crate::build_state::std_ledger())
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
        pub use crate::trust::{
            TRUST_UNRESOLVED as UNRESOLVED, Trust, trust_analyse as analyse, trust_render as render,
        };
        pub use nikaia_compiler::trust::Wrote;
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
        Diagnostic, refusal_at, refused_finding, render, render_finding, render_refusal, translate,
        translate_units,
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
