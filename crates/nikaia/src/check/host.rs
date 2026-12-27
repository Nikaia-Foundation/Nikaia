//! **What the checker's Nikaia half asks of the compiler** (ADR-294, #125,
//! #558, C-4): `CheckHost` (`tools/check_host.nika`) over the parsed files and
//! what the build may read. A stub in `mod.rs` makes one of these per call -
//! it holds borrows and nothing else - and hands it to the Nikaia method.

use super::*;
use nikaia_compiler::build_eval::{BtRead, BtRefusal};
use nikaia_compiler::build_values::BuildValue;
use nikaia_compiler::check_host::{CheckBuilt, CheckComputed, CheckHost};
use nikaia_compiler::check_walked::{CheckWalkedPasses, CheckWalkedProved};
use nikaia_compiler::escapes::decoded;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

pub(super) struct Host<'a> {
    pub(super) parsed: &'a Parsed,
    pub(super) beside: &'a [&'a Parsed],
    pub(super) here: Option<usize>,
    pub(super) reads: &'a Reads,
    pub(super) own: &'a Ledger,
    pub(super) library: &'a Ledger,
    /// The two ledgers' method indexes the walk holds: the package's where it
    /// made them once (#2685), else the walk's own (#4396).
    pub(super) own_methods: &'a nikaia_compiler::ty::MethodIndex,
    pub(super) library_methods: &'a nikaia_compiler::ty::MethodIndex,
    /// The package's facts, made once for all its files (#2685), or `None`
    /// where each check makes its own.
    pub(super) package: Option<&'a super::PackageFacts<'a>>,
    /// The program's digests, shared by every `comptime` of the check (#4211).
    pub(super) keys: &'a crate::comptime_run::ProgramKeys,
}

impl Host<'_> {
    /// **Every file of the program** (Part I 9.1), this one among them, and
    /// where this one stands; a check handed none is this file alone.
    fn files(&self) -> (Vec<&Parsed>, usize) {
        let mut files: Vec<&Parsed> = Vec::from(self.beside);
        let here = match self.here {
            Some(here) => here,
            None => {
                files.insert(0, self.parsed);
                0
            }
        };
        (files, here)
    }
}

/// The name a call run for a claim is computed under: none a program can
/// spell, so no `comptime` of the program is left out for it.
const CLAIM_BOUND: &str = "__nikaia_claim_value";

impl Host<'_> {
    /// **A call an open claim reads, run as a `comptime` is**
    /// ([ADR-359](../../../../docs/specification/adr/adr-359.md) D11, D12):
    /// compiled with the program's own lowering and run under ADR-321's
    /// bounds, never interpreted. `call` is the call as written, `callee` its
    /// ledger key and `args` its arguments' values; `comptimes` the program's
    /// integer `comptime`s, which the callee may read.
    ///
    /// **Only a `sync` callee that touches nothing runs**: `args read`, which
    /// a `comptime` may do, is the builder's arguments at build time and the
    /// user's when the program runs, so its value would not be the program's.
    pub(super) fn run_for_a_claim(
        &self,
        call: &Expr,
        callee: &str,
        args: &[i64],
        comptimes: &BTreeMap<String, i64>,
    ) -> crate::prove::ClaimRun {
        use crate::prove::ClaimRun;
        use nikaia_compiler::integers::{integer_as_count, integer_of_count};
        let not_run = |why: &str| ClaimRun::NotRun(why.to_text());
        if !self.somewhere() {
            return not_run("This build has no place to compile build-time code in.");
        }
        let Some(contract) = self.own.functions.get(callee) else {
            return not_run("It is not a function of this package.");
        };
        if let Some(because) = nikaia_compiler::build_eval::bt_may_not_run(contract) {
            return not_run(&because);
        }
        if !contract.touches.is_empty() {
            return not_run(
                "It reads the program's arguments, which while the program is built are the \
                 builder's, not the user's.",
            );
        }
        if !contract.fails_with.is_empty() {
            return not_run("It can throw, and a claim reads only a value it hands back.");
        }
        let Some(result) = contract
            .signature
            .as_ref()
            .and_then(|signature| signature.result.clone())
        else {
            return not_run("Nothing says what it hands back.");
        };
        let Expr::Call { func, .. } = call else {
            return not_run("It is not a call of a function by name.");
        };
        let func = match &**func {
            Expr::Variable(name, _) => Expr::Variable(*name, crate::ast::NodeId::fresh()),
            Expr::Path(segments, _) => Expr::Path(segments.clone(), crate::ast::NodeId::fresh()),
            _ => return not_run("It is not a call of a function by name."),
        };
        let value = Expr::Call {
            func: nikaia_std::block::Boxed::new(func),
            args: args
                .iter()
                .map(|value| crate::ast::int_literal(value.unsigned_abs(), *value < 0))
                .collect(),
            config: Vec::new(),
            id: crate::ast::NodeId::fresh(),
        };
        let known: BTreeMap<String, BuildValue> = comptimes
            .iter()
            .map(|(name, value)| (name.clone(), BuildValue::Int(integer_of_count(*value))))
            .collect();
        match self.compute_comptime(
            &value,
            &result,
            CLAIM_BOUND,
            &known,
            &BTreeMap::new(),
            None,
            None,
        ) {
            CheckComputed::Value(BuildValue::Int(n)) => match integer_as_count(&n) {
                Some(value) => ClaimRun::Value(value),
                None => not_run("Its value is more than a whole number of the proof holds."),
            },
            CheckComputed::Value(_) => not_run("It did not hand back a whole number."),
            CheckComputed::Forbidden { callee, because } => ClaimRun::NotRun(format!(
                "`{callee}` may not run while the program is built: {because}"
            )),
            CheckComputed::Stopped(detail) => stopped_as_said(&detail),
            CheckComputed::NotHere(_) | CheckComputed::Refused { .. } => {
                not_run("This compiler can't compile it while the program is built.")
            }
        }
    }
}

/// **A run that stopped, in the words the program would print**
/// (ADR-321 D16, D17), or a bound of the build it went past (D7, D10), which
/// is no stop of the program: the claim stays a check.
fn stopped_as_said(detail: &str) -> crate::prove::ClaimRun {
    use crate::prove::ClaimRun;
    if let Some(over) = detail
        .lines()
        .find_map(|line| line.strip_prefix("nikaia-build-time: "))
    {
        return ClaimRun::NotRun(format!(
            "It went past what a build-time run may spend: {}",
            over.trim()
        ));
    }
    let line = detail
        .lines()
        .find(|line| line.contains("the program stopped"))
        .unwrap_or(detail);
    let said = line
        .split_once("the program stopped: ")
        .map(|(_, said)| said)
        .unwrap_or(line);
    ClaimRun::Stopped(said.trim().trim_end_matches('.').to_text())
}

impl CheckHost for Host<'_> {
    fn hole(&self, site: u32, text: &str) -> Option<Expr> {
        self.parsed.hole(site, text).ok()
    }

    fn kept_call(
        &self,
        func: &Expr,
        arity: i64,
        receiver: bool,
    ) -> (Vec<winnow_grammar::Symbol>, Expr) {
        self.parsed
            .kept_function_call(func, arity as usize, receiver)
    }

    fn intern(&self, text: &str) -> winnow_grammar::Symbol {
        self.parsed.interner.intern_string(text)
    }

    fn free_calls(&self, body: &crate::ast::Block) -> BTreeSet<String> {
        crate::ledger_columns::locks_free_calls(self.parsed, body)
    }

    fn literal_holes(&self, literal: &Expr) -> Vec<Expr> {
        nikaia_compiler::emit_holes::emit_holes_literal(self.parsed, &self.parsed.interner, literal)
    }

    fn evaluate(&self, value: &Expr, held: &BTreeMap<String, BuildValue>) -> CheckBuilt {
        let known = |name: &str| -> Option<BuildValue> { held.get(name).cloned() };
        let outcome = crate::build_eval_host::evaluate(
            value,
            self.parsed,
            self.beside,
            self.reads,
            &known,
            Some((self.own, self.library)),
        );
        match outcome {
            Ok(value) => CheckBuilt::Value(value),
            Err(BtRefusal::Unevaluable) => CheckBuilt::Unevaluable,
            Err(BtRefusal::OutOfBounds { at, len }) => CheckBuilt::OutOfBounds { at, len },
            Err(BtRefusal::Circular { ring }) => CheckBuilt::Circular { ring },
            Err(BtRefusal::NotHere { what, why, way_out }) => {
                CheckBuilt::NotHere { what, why, way_out }
            }
            Err(BtRefusal::MayNotRead { path, why }) => CheckBuilt::MayNotRead { path, why },
            Err(BtRefusal::PathIsComputed) => CheckBuilt::PathIsComputed,
            Err(BtRefusal::GrammarWall { owner, rule, why }) => {
                CheckBuilt::GrammarWall { owner, rule, why }
            }
        }
    }

    fn compute_comptime(
        &self,
        value: &Expr,
        found: &Ty,
        bound: &str,
        known: &BTreeMap<String, BuildValue>,
        typed: &BTreeMap<String, Ty>,
        steps: Option<u64>,
        bytes: Option<u64>,
    ) -> CheckComputed {
        let (files, here) = self.files();
        let typed = |name: &str| typed.get(name).cloned();
        let build_time_dir = self.reads.build_time_dir();
        let known = |name: &str| known.get(name).cloned();
        let mut bounds = build_time_dir.bounds();
        if let Some(steps) = steps {
            bounds.steps = steps;
        }
        if let Some(bytes) = bytes {
            bounds.bytes = bytes;
        }
        match crate::comptime_run::compute(
            &files,
            here,
            bound,
            value,
            found,
            &known,
            &typed,
            self.library,
            build_time_dir,
            bounds,
            self.own,
            self.keys,
        ) {
            crate::comptime_run::Computed::Value(computed) => CheckComputed::Value(computed),
            crate::comptime_run::Computed::Forbidden { callee, because } => {
                CheckComputed::Forbidden {
                    callee,
                    because: because.to_text(),
                }
            }
            crate::comptime_run::Computed::Stopped(detail) => CheckComputed::Stopped(detail),
            crate::comptime_run::Computed::NotHere(why) => CheckComputed::NotHere(why),
            crate::comptime_run::Computed::Refused { message, at } => {
                CheckComputed::Refused { message, at }
            }
        }
    }

    fn cpu_level(&self) -> String {
        crate::comptime_run::cpu_level()
    }

    fn cpu_arch(&self) -> String {
        crate::comptime_run::cpu_arch()
    }

    fn somewhere(&self) -> bool {
        self.reads.build_time_dir().somewhere()
    }

    fn decoded(&self, literal: &str) -> Option<String> {
        decoded(literal)
    }

    fn composed(&self, text: &str) -> String {
        nikaia_std::text::normalized(text, nikaia_std::text::Form::Nfc)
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

    fn value_fn(&self) -> String {
        crate::comptime_run::VALUE_FN.to_text()
    }

    fn holes_read(&self, literal: &Expr) -> Vec<(Expr, Vec<(String, String)>)> {
        nikaia_compiler::emit_holes::emit_holes_literal_bound(
            self.parsed,
            &self.parsed.interner,
            literal,
        )
    }

    fn float_text(&self, number: f64) -> String {
        format!("{number:?}")
    }

    fn type_of(&self, ty: &crate::ast::Type) -> Ty {
        self.parsed.written_ty(ty)
    }

    fn constants_beside(&self) -> Vec<(String, Ty)> {
        let mut found = Vec::new();
        for (at, other) in self.beside.iter().enumerate() {
            if Some(at) == self.here {
                continue;
            }
            for item in &other.program.items {
                let Item::Comptime { name, ty, .. } = &item.node else {
                    continue;
                };
                let declared = ty
                    .as_ref()
                    .map(|ty| other.written_ty(ty))
                    .unwrap_or(Ty::Unknown);
                found.push((other.text(*name).to_text(), declared));
            }
        }
        found
    }

    fn impl_parameters(&self, target: &crate::ast::Type) -> Vec<String> {
        let declared = crate::contracts::declared_types(self.parsed);
        crate::contracts::impl_parameters(self.parsed, target, &declared)
    }

    fn instantiations_beside(
        &self,
        at: i64,
        modules: &BTreeSet<String>,
        copies: &Copies,
    ) -> CheckFacts {
        instantiations_in(
            self.beside[at as usize],
            self.beside,
            self.own,
            self.library,
            modules,
            copies,
            self.reads,
        )
    }

    fn an_escape_nothing_names(&self, text: &str) -> Option<nikaia_compiler::escapes::NotAnEscape> {
        nikaia_compiler::escapes::an_escape_nothing_names(text)
    }
}

/// **The passes the walk runs once it is over** (`check_walked.nika`,
/// `CheckWalkedPasses`): each reads the parsed file whole, which only Rust
/// holds.
impl CheckWalkedPasses for Host<'_> {
    fn dsl_findings(&self) -> Vec<Finding> {
        nikaia_compiler::dsl::check(&self.parsed.interner, &self.parsed.program.items)
            .into_iter()
            .map(crate::traits::from_nikaia)
            .collect()
    }

    fn nonnegative(&self, facts: &CheckFacts, nodes: &BTreeSet<i64>) -> BTreeSet<i64> {
        crate::bounds_walked(
            self.parsed,
            self.beside,
            facts,
            &[self.own, self.library],
            nodes,
            // What the checker accepts does not depend on an optimization
            // (ADR-prover-loops-v1 D10).
            false,
        )
        .nonnegative
    }

    fn indices(&self, facts: &CheckFacts) -> BTreeSet<i64> {
        crate::bounds_walked(
            self.parsed,
            self.beside,
            facts,
            &[self.own, self.library],
            &BTreeSet::new(),
            // What the checker accepts does not depend on an optimization
            // (ADR-prover-loops-v1 D10).
            false,
        )
        .indices
        .into_iter()
        .collect()
    }

    fn proved(&self, facts: &CheckFacts) -> CheckWalkedProved {
        let keys: BTreeSet<(i64, i64)> = facts.claims.keys().cloned().collect();
        let comptimes = crate::prove::comptimes_of(
            self.parsed,
            &facts.comptime_values,
            &facts.whole_lets,
            &facts.method_callees,
            &facts.field_owners,
            &facts.outside,
            &facts.zero_divisors,
            &facts.arithmetic,
            &facts.divisions,
            &facts.unfit_numbers,
            &facts.map_indices,
            nikaia_compiler::prove_run::prove_failures(facts),
        );
        let runner = |call: &Expr, callee: &str, args: &[i64]| {
            self.run_for_a_claim(call, callee, args, &comptimes.by_name)
        };
        let run: Option<crate::prove::ClaimRunner<'_>> = match self.somewhere() {
            true => Some(&runner),
            false => None,
        };
        // What the bounds walk finds of each result (#4841), and what it found
        // of the package's other files' (#4985).
        let related =
            || crate::bounds_related(self.parsed, self.beside, facts, self.own, self.library);
        let proved = crate::prove::prove(
            self.parsed,
            self.own,
            self.library,
            &keys,
            &comptimes,
            run,
            &related,
        );
        CheckWalkedProved {
            findings: proved.findings,
            held: proved.held,
            entries: proved.entries,
            reaches: proved.reaches,
            published: proved.published,
            std_claims: proved.std_claims,
            outside: proved.outside,
            summaries: proved.summaries,
            raw_paths: proved.raw_paths,
        }
    }

    fn outside(&self, facts: &CheckFacts) -> crate::prove::ProverOutside {
        crate::prove::outside_of(
            self.parsed,
            self.own,
            self.library,
            &facts.method_callees,
            &facts.field_owners,
        )
    }

    fn view_findings(&self, lets: &crate::views::LetTypes) -> Vec<Finding> {
        match self.package {
            Some(package) => {
                crate::views::check_in(self.parsed, self.own, self.library, &package.results, lets)
            }
            None => crate::views::check(self.parsed, self.own, self.library, lets),
        }
    }

    fn view_change_findings(
        &self,
        lent: &BTreeSet<i64>,
        coalesced: &BTreeSet<i64>,
        mut_viewed: &BTreeSet<i64>,
        receiver_views: &BTreeSet<i64>,
        view_holders: &BTreeSet<i64>,
        entries: &BTreeSet<i64>,
        read_copies: &BTreeSet<i64>,
        walks: &BTreeSet<i64>,
        cut_gives: &BTreeSet<i64>,
        positions: &crate::view_changes::Positions,
        lent_fields: &BTreeSet<i64>,
        callees: &crate::view_changes::Callees,
        lent_args: &BTreeSet<i64>,
        read_ahead: &BTreeSet<i64>,
        copied_views: &BTreeSet<i64>,
        handed_as: &crate::view_changes::Handed,
        copied: &BTreeSet<i64>,
        taking: &BTreeSet<i64>,
    ) -> Vec<Finding> {
        crate::view_changes::analyse(
            self.parsed,
            self.own,
            self.library,
            self.own_methods,
            self.library_methods,
            lent,
            coalesced,
            mut_viewed,
            receiver_views,
            view_holders,
            entries,
            read_copies,
            walks,
            cut_gives,
            positions,
            lent_fields,
            callees,
            lent_args,
            read_ahead,
            copied_views,
            handed_as,
            copied,
            taking,
        )
        .0
    }

    fn tethered(
        &self,
    ) -> (
        Option<Vec<nikaia_compiler::buffers::BufferPlan>>,
        Vec<Finding>,
    ) {
        // The views the package declares, made once for all its files
        // (#2685), and the ledgers' method indexes the walk holds (#4396).
        let made;
        let beside = match self.package {
            Some(package) => &package.keep,
            None => {
                made = crate::ledger_columns::keep_beside(self.beside);
                &made
            }
        };
        let mut plans = crate::ledger_columns::keep_buffer_plans_indexed(
            self.parsed,
            Some(beside),
            self.own,
            self.library,
            self.own_methods,
            self.library_methods,
        );
        let std = crate::contracts::std_ledger();
        let kept = (std::ptr::eq(self.library, std) || self.library == std).then(|| plans.clone());
        (kept, crate::ledger_columns::tether_refusals_of(&mut plans))
    }

    fn trait_findings(&self) -> Vec<Finding> {
        crate::traits::check(self.parsed, self.own, self.library)
    }

    fn type_findings(&self) -> Vec<Finding> {
        crate::types::check(self.parsed, self.own, self.library)
    }
}
