#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/contracts/trust.rs
//
// Where a program's bytes came from (ADR-010).
//
// **The adapter of `nikaia-std/src/compiler/trust.nika`** (ADR-294 D1, D2): the
// module's decisions - which written root is a way around the root check, and
// what `--trust` says - are Nikaia. What stays here is what it reads, which is
// the compiler's: the call walk and the ledger, handed over as names, `bool`s
// and line numbers.
//
// `Trusted ⊑ Untrusted`, joined in the safe direction: one untrusted input
// makes the result untrusted. The sources are `std`'s, stated in its ledger
// (ADR-020) - a file the operator named, a pipe they connected, the arguments
// they typed - and a program's own trust is the join over the ones it calls.
//
// **The program's join, and each map's.** `analyse` joins over every source
// the program reads: where none is untrusted, every map keeps the fast hash.
// Where one is, a map is fast only where `trusted_maps` follows everything it
// is keyed by to a source that is trusted (#431, ADR-010 D1: trust is a
// container's). A program holds several inputs - files, sockets, arguments -
// and one untrusted among them no longer slows the maps the others fill.
//
// **A barrier widens to untrusted, never the other way** (ADR-010 D1). A call
// this compiler cannot resolve could be anything, so a program that reaches one
// whose result it then treats as input has no proof of who chose those bytes.
// What Stage 0 can reach is `std`, which states all of its sources, so today
// there is no such call - and `Reason::Unresolved` is what will carry it when
// there is.

use crate::ast::Span;
use crate::contracts::LedgerOps;
use crate::parser::Parsed;

use super::{Ledger, Provenance};
use crate::contracts::SignatureOps;

/// What the analysis concluded, and what it concluded it from.
#[derive(Debug, Clone)]
pub struct Trust {
    pub provenance: Provenance,
    /// Every source the program calls, in the order they were found, with what
    /// each contributed. This is what `--trust` prints: the choice is visible,
    /// never a mystery (ADR-010 D7).
    pub reasons: Vec<Reason>,
    /// Every path call whose root is a **word** rather than a directory
    /// ([ADR-108](../../../docs/specification/adr/adr-108.md) D4).
    ///
    /// `Anywhere` is the one way around the root check, and the security review
    /// of a program's file access is this list. A `Dir` whose root is the literal
    /// `"/"` is in it too, because that is the same thing in another spelling.
    pub roots: Vec<Root>,
}

#[derive(Debug, Clone)]
pub struct Reason {
    /// The source, as the ledger names it.
    pub source: String,
    pub provenance: Provenance,
    /// Where a call wrote `trusted: true`
    /// ([ADR-365](../../../docs/specification/adr/adr-365.md) D2): `None`
    /// where the ledger's provenance is the answer, `Some(None)` for a call in
    /// another file of the package, `Some(Some(span))` for one in this file.
    pub marked: Option<Option<Span>>,
}

/// One call that wrote a root the review wants to see
/// ([ADR-108](../../../docs/specification/adr/adr-108.md) D4).
#[derive(Debug, Clone)]
pub struct Root {
    /// The entry, as the ledger names it.
    pub entry: String,
    pub wrote: Wrote,
    /// The statement the call stands in, which is the granularity every other
    /// report here uses.
    pub span: Span,
}

/// Which of the two spellings D4 lists a root is, declared in Nikaia
/// (`nikaia-std/src/compiler/trust.nika`).
pub use nikaia_std::compiler::trust::Wrote;

/// What `--trust` names where a method call could not be resolved, so the
/// program has no proof of who chose the bytes it read.
pub const UNRESOLVED: &str = "a method call this compiler could not resolve";

/// The provenance of this program's input.
pub fn analyse(parsed: &Parsed, library: &Ledger) -> Trust {
    join(&[parsed], Some(parsed), library, None)
}

/// **The trust of a package: the join over all its files** (ADR-010 D9, #581).
///
/// A map's hasher is one type for the whole package, so the answer cannot
/// depend on which file is asked: a socket read in one file makes every file's
/// maps keyed, whatever order the files are in. The roots are the package's.
pub fn analyse_package(package: &[&Parsed], library: &Ledger) -> Trust {
    join(package, None, library, None)
}

/// The same, for a caller that already ran the ledger's pass over this
/// package against this `library` (`Ledger::infer_package_checked`): its
/// checked units are what the join would compute again (#667).
pub fn analyse_package_checked(
    package: &[&Parsed],
    library: &Ledger,
    checked: &[crate::check::Checked],
) -> Trust {
    join(package, None, library, Some(checked))
}

/// [`analyse`], for a caller that already ran the ledger's pass over this
/// one file against this `library`: its checked unit is what the join would
/// compute again (#2150).
pub fn analyse_checked(
    parsed: &Parsed,
    library: &Ledger,
    checked: &[crate::check::Checked],
) -> Trust {
    join(&[parsed], Some(parsed), library, Some(checked))
}

/// One file's roots, with the provenance and the reasons of the **package**
/// it is a file of: what `--trust` prints per file, and what the emitter
/// writes for it, are the one answer.
pub fn analyse_in(parsed: &Parsed, package: &[&Parsed], library: &Ledger) -> Trust {
    join(package, Some(parsed), library, None)
}

fn join(
    package: &[&Parsed],
    only: Option<&Parsed>,
    library: &Ledger,
    checked: Option<&[crate::check::Checked]>,
) -> Trust {
    let mut reasons: Vec<Reason> = Vec::new();
    let mut roots: Vec<Root> = Vec::new();

    // **The walk is Nikaia** (`tools/foreign.nika`, #125): every call by name
    // a body makes, with what it hands a parameter called `root` where the
    // callee has one.
    let root_at = |name: &str| -> i64 {
        library
            .lookup(name)
            .and_then(|(_, contract)| contract.signature.as_ref())
            .and_then(|s| s.arguments().iter().position(|(param, _)| param == "root"))
            .map_or(-1, |at| at as i64)
    };
    for file in package {
        let own_file = only.is_none_or(|only| std::ptr::eq(*file, only));
        for seen in crate::foreign::seen(file, &root_at) {
            let crate::foreign::Seen::Call {
                name,
                wrote,
                span,
                trusted,
                literals,
                ..
            } = seen
            else {
                continue;
            };
            let Some((key, contract)) = library.lookup(&name) else {
                continue;
            };
            // **`trusted: true` at the call** (ADR-365 D2): the operator chose
            // these bytes, whatever the ledger says of the source. So did a
            // read of the environment by a name no CGI host fills (ADR-397
            // D1, D2), with no marker to record.
            if let Some(provenance) = contract.provenance {
                let first = literals.first().and_then(|first| first.as_deref());
                let (provenance, marked) = if trusted {
                    (Provenance::Trusted, Some(own_file.then_some(span)))
                } else if nikaia_std::compiler::trust::read_by_operator(contract, first) {
                    (Provenance::Trusted, None)
                } else {
                    (provenance, None)
                };
                let same = |r: &Reason| {
                    r.source == key
                        && r.provenance == provenance
                        && r.marked.is_some() == marked.is_some()
                };
                if !reasons.iter().any(same) {
                    reasons.push(Reason {
                        source: key.clone(),
                        provenance,
                        marked,
                    });
                }
            }
            if let Some(wrote) = wrote
                && own_file
            {
                roots.push(Root {
                    entry: key,
                    wrote,
                    span,
                });
            }
        }
    }

    // **A source read through a method** (#472, ADR-288): `c.read()` is
    // `net::Connection::read` once the receiver's type is known, which only
    // the checker knows. The ledger's own pass asks it and records each
    // function's resolved keys.
    //
    // **And one it could not resolve counts as untrusted** (ADR-010 D1: a
    // barrier widens, never the other way). A map that gets the keyed hash
    // needlessly is slower; the opposite is an attack.
    let computed;
    let checked = match checked {
        Some(checked) => checked,
        None => {
            // On every core (#3112): a package's join infers it again.
            computed = super::infer_package_with(package, &[], library, true, false).1;
            &computed
        }
    };
    // **A method call that wrote `trusted: true`** (ADR-365 D2), and one
    // that did not, by the key the checker resolved its receiver to: the
    // walk is Nikaia (`tools/trust.nika`).
    for (file, unit) in package.iter().zip(checked) {
        let own_file = only.is_none_or(|only| std::ptr::eq(*file, only));
        let calls = nikaia_std::compiler::trust::source_calls(
            &file.program,
            &file.interner,
            library,
            &unit.facts.method_callees,
            &mut |expr: &crate::ast::Expr| crate::emit::literal_expressions(file, expr),
        );
        for call in calls.iter().filter(|call| call.method) {
            let Some((key, contract)) = library.lookup(&call.source) else {
                continue;
            };
            let Some(provenance) = contract.provenance else {
                continue;
            };
            let (provenance, marked) = if call.marked {
                let at = Span {
                    start: call.at as u32,
                    end: call.at as u32,
                };
                (Provenance::Trusted, Some(own_file.then_some(at)))
            } else {
                (provenance, None)
            };
            let same = |r: &Reason| {
                r.source == key
                    && r.provenance == provenance
                    && r.marked.is_some() == marked.is_some()
            };
            if !reasons.iter().any(same) {
                reasons.push(Reason {
                    source: key,
                    provenance,
                    marked,
                });
            }
        }
    }
    let mut unresolved = false;
    for calls in checked.iter().flat_map(|c| c.methods.values()) {
        unresolved |= calls.unresolved;
        for key in &calls.resolved {
            let Some((key, contract)) = library.lookup(key) else {
                continue;
            };
            if let Some(provenance) = contract.provenance
                && !reasons.iter().any(|r| r.source == key)
            {
                reasons.push(Reason {
                    source: key,
                    provenance,
                    marked: None,
                });
            }
        }
    }
    // **`main`'s parameters are words of the command line**
    // ([ADR-399](../../../docs/specification/adr/adr-399.md) D1): a source
    // with no call to see, and no marker (`tools/trust.nika`).
    if package.iter().any(|file| {
        nikaia_std::compiler::trust::takes_the_command_line(&file.program, &file.interner)
    }) {
        reasons.push(Reason {
            source: nikaia_std::compiler::trust::main_parameters_source(),
            provenance: Provenance::Untrusted,
            marked: None,
        });
    }
    if unresolved {
        reasons.push(Reason {
            source: UNRESOLVED.to_text(),
            provenance: Provenance::Untrusted,
            marked: None,
        });
    }

    reasons.sort_by(|a, b| a.source.cmp(&b.source));
    roots.sort_by_key(|r| r.span.at());

    // A program that reads nothing has no input to distrust. Its maps are keyed
    // by what it wrote itself, which is the compiled-in case ADR-010 D2 calls
    // trusted.
    let provenance = reasons
        .iter()
        .map(|r| r.provenance)
        .fold(Provenance::Trusted, |all, one| all.join(&one));

    Trust {
        provenance,
        reasons,
        roots,
    }
}

/// What `nikaia --explain --trust` prints
/// ([ADR-010](../../../docs/specification/adr/adr-010.md) D7, and
/// [ADR-108](../../../docs/specification/adr/adr-108.md) D4's listing).
///
/// **The file and its text, because a site is a line.** Provenance is a
/// property of the program and wanted neither; a root is written somewhere, and
/// *the security review of a program's file access is that list* — which a list
/// without line numbers is not.
pub fn render(trust: &Trust, path: &str, source: &str) -> String {
    use nikaia_std::compiler::trust as nika;
    let reasons: Vec<nika::Reason> = trust
        .reasons
        .iter()
        .map(|r| nika::Reason {
            source: r.source.clone(),
            untrusted: r.provenance == Provenance::Untrusted,
            marked_at: match &r.marked {
                None => String::new(),
                Some(None) => "a call in another file of this package".to_text(),
                Some(Some(span)) => format!(
                    "{path}:{}",
                    winnow_grammar::span::line_column(source, span.at()).0
                ),
            },
        })
        .collect();
    // **A site is a line and a column**, counted here where the source is:
    // what crosses into Nikaia is two numbers.
    let places: Vec<nika::Place> = trust
        .roots
        .iter()
        .map(|root| {
            let (line, column) = winnow_grammar::span::line_column(source, root.span.at());
            nika::Place {
                line: line as i64,
                column: column as i64,
                entry: root.entry.clone(),
                wrote: root.wrote,
            }
        })
        .collect();
    nika::render(
        trust.provenance == Provenance::Untrusted,
        &reasons,
        &places,
        path,
    )
}

/// **`--trust` with the log sinks that escape** (ADR-398 D5): [`render`], then
/// the sinks that write untrusted text escaped — none where nothing read is
/// untrusted, as the emitter escapes none there.
pub fn render_with_escapes(
    trust: &Trust,
    parsed: &Parsed,
    library: &Ledger,
    path: &str,
    source: &str,
) -> String {
    use nikaia_std::compiler::trust as nika;
    let mut out = render(trust, path, source);
    let plan = if trust.provenance == Provenance::Untrusted {
        nika::escaped_sinks(&parsed.program, &parsed.interner, library)
    } else {
        nika::no_escapes()
    };
    out.push_str(&nika::render_escapes(&plan, &source.to_text(), path));
    out
}

/// **The maps that keep the fast hash in a program that reads untrusted input**
/// ([ADR-010](../../../docs/specification/adr/adr-010.md) D1, #431): trust is
/// a container's, the join of what goes into it, and not the program's.
///
/// By the `let` that makes each one, by the byte its statement starts at. A map
/// is one only where all of this is seen:
///
/// * it is made by that `let` (`let m = collections::HashMap()`) and its name
///   is bound nowhere else in the function;
/// * it never leaves the function: every use of the name is a method call on
///   it other than `clone`, an index into it, or the iterable of a `for` - so
///   its type is nowhere another function or a field names;
/// * every argument of every method call on it, and every index into it, is
///   made only of what the program wrote itself and of what a trusted source
///   handed back, each name followed to the binding it reads.
///
/// **Everything not seen is untrusted** (D1, a barrier widens): a parameter, a
/// pattern's binding, a function of the program's own, a method that is a
/// source somewhere in `std` by its name, and any shape this does not read. A
/// map that gets the keyed hash needlessly is slower; the opposite is an
/// attack.
pub fn trusted_maps(parsed: &Parsed, library: &Ledger) -> MapPlan {
    nikaia_std::compiler::trust::trusted_maps(&parsed.program, &parsed.interner, library)
}

/// The `let`s, parameters and results that keep the fast hash
/// (`nikaia-std/src/compiler/trust.nika`).
pub use nikaia_std::compiler::trust::MapPlan;
