//! **What the build-time folder asks the compiler**
//! ([ADR-287](../../../docs/specification/adr/adr-287.md) D6,
//! [ADR-321](../../../docs/specification/adr/adr-321.md) D1): the folder is
//! `tools/build_eval.nika`, and it finds a `comptime`, a variant and a grammar
//! rule in the program's files itself (ADR-294, #125). This holds only what
//! Nikaia cannot hold: the names a walk above it already worked out (a
//! closure), what a build may read (`Reads`, behind a lock) and the run of a
//! grammar (`BuildTimeDir`).

use nikaia_compiler::build_eval::{BtHost, BtRan, BtRead, BtRefusal, bt_evaluate};
use nikaia_compiler::build_values::BuildValue;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

use crate::assets::Reads;
use crate::ast::Expr;
use crate::parser::Parsed;
use nikaia_compiler::ty::Ty;

/// **What an initialiser of literals comes to**, folded while the program is
/// built: `parsed` is the file being checked, `beside` every file of the
/// program (a variant or a grammar may be declared in any of them), `reads`
/// what this build may read ([ADR-310](../../../docs/specification/adr/adr-310.md):
/// [`Reads::none`] turns the whole class off) and `known` the names already
/// worked out. `outer` is the ledger of `parsed`'s package and the library beside
/// it, whose recorded defaults a grammar's run reads. A refusal is the tools' `BtRefusal` held in place, as the
/// lowered tools allow it (`result_large_err`).
#[allow(clippy::result_large_err)]
pub(crate) fn evaluate(
    expr: &Expr,
    parsed: &Parsed,
    beside: &[&Parsed],
    reads: &Reads,
    known: impl Fn(&str) -> Option<BuildValue>,
    outer: Option<(&nikaia_compiler::ty::Ledger, &nikaia_compiler::ty::Ledger)>,
) -> Result<BuildValue, BtRefusal> {
    let mut units: Vec<&Parsed> = vec![parsed];
    units.extend(beside.iter().copied());
    let views: Vec<_> = units.iter().map(|parsed| parsed.view()).collect();
    let host = Host {
        units: &units,
        reads,
        known: &known,
        outer,
    };
    bt_evaluate(expr, &views, &host).map_err(|thrown| thrown.split().0)
}

/// The files by number (0 is the one being checked), for the run of a grammar.
struct Host<'h> {
    units: &'h [&'h Parsed],
    reads: &'h Reads,
    known: &'h dyn Fn(&str) -> Option<BuildValue>,
    outer: Option<(
        &'h nikaia_compiler::ty::Ledger,
        &'h nikaia_compiler::ty::Ledger,
    )>,
}

impl BtHost for Host<'_> {
    fn known(&self, name: &str) -> Option<BuildValue> {
        (self.known)(name)
    }

    fn run_grammar(&self, at: i64, which: &str, rule: &str, result: &Ty, input: &str) -> BtRan {
        let ask = crate::grammar_run::Ask {
            grammar: which,
            rule,
            input,
            result,
            units: &self.units[1..],
        };
        let recorded = self.outer.map(|(own, library)| {
            crate::comptime_run::recorded_defaults(own, library, self.units[0], self.units)
        });
        let outcome = crate::comptime_run::defaults_of_a_grammar_run(recorded, || {
            self.reads
                .build_time_dir()
                .run(self.units[at as usize], &ask)
        })
        .and_then(|dump| crate::grammar_run::decode(&dump));
        match outcome {
            Ok(value) => BtRan {
                found: true,
                value: Some(value),
                wall: None,
            },
            Err(why) => BtRan {
                found: true,
                value: None,
                wall: Some(why),
            },
        }
    }

    fn read(&self, path: &str) -> BtRead {
        match self.reads.read(path) {
            Ok(text) => BtRead {
                text: Some(text),
                denied: None,
            },
            Err(why) => BtRead {
                text: None,
                denied: Some(why),
            },
        }
    }
}
