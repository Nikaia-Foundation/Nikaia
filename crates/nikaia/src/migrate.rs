//! `nikaia migrate views-3 PATH...` (ADR-views-v5 D4, #1213 step 6). The
//! rewriting is Nikaia (`tools/migrate_views3.nika`); this is the adapter: it
//! finds the files, hands the tool the parameters the keep inference names
//! (the checker's own, `tools/keeps.nika`, read through the ledger), and
//! writes back what changed.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use orchestrator::cache::Layout;

use crate::ast::Expr;
use crate::build_state::std_ledger;
use crate::parser::{Parsed, parse_to_ast, parse_unrefined};
use crate::project::EXTENSION;
use nikaia_compiler::ty::Ledger;

/// `nikaia migrate views-3 PATH...`: the exit code. Each file named, and each
/// `.nika` and `.md` file under a directory named, is rewritten in place where
/// it changes, and named. A file of a package with Nikaia dependencies is
/// refused: the keep inference would need the dependencies' ledgers.
pub fn run(named: &[PathBuf]) -> Result<i32> {
    let mut files = Vec::new();
    for path in named {
        match path.is_dir() {
            true => files_under(path, &mut files)?,
            false => files.push(path.clone()),
        }
    }
    let mut code = 0;
    for file in &files {
        let source = std::fs::read_to_string(file)
            .with_context(|| format!("cannot read {}", file.display()))?;
        let migrated = if file.extension().is_some_and(|e| e == "md") {
            nikaia_compiler::migrate_views3::migrate_views3_markdown(&source, &mut keeps_alone)
        } else {
            match keeps_in_package(file)? {
                Package::None => {
                    nikaia_compiler::migrate_views3::migrate_views3_nika(&source, &mut keeps_alone)
                }
                Package::Keeps(dropped, keep_at) => {
                    let by_value = nikaia_compiler::migrate_views3::migrate_views3_selves(&source);
                    let lent = nikaia_compiler::migrate_views3::migrate_views3_lent(&source);
                    nikaia_compiler::migrate_views3::migrate_views3_code(
                        &dropped, &keep_at, &by_value, &lent,
                    )
                }
                Package::Refused(root) => {
                    eprintln!(
                        "{}: not migrated: its package {} has Nikaia dependencies, whose ledgers \
                         the keep inference would need",
                        file.display(),
                        root.display()
                    );
                    code = 1;
                    continue;
                }
            }
        };
        // A trait's `ref` result whose source the old declaration does not fix
        // keeps its `ref`, and the choices are named (ADR-views-v5 D14).
        // A Markdown file is asked block by block, its lines counted in the file.
        let unwritten = if file.extension().is_some_and(|e| e == "md") {
            nikaia_compiler::migrate_views3::migrate_views3_markdown_unwritten(&source)
        } else {
            nikaia_compiler::migrate_views3::migrate_views3_unwritten(&source)
        };
        for unwritten in unwritten {
            eprintln!("{}:{unwritten}", file.display());
            code = 1;
        }
        if migrated != source {
            std::fs::write(file, &migrated)
                .with_context(|| format!("cannot write {}", file.display()))?;
            println!("migrated {}", file.display());
        }
    }
    Ok(code)
}

/// `nikaia migrate print-throws PATH...` (ADR-392, #1360): the exit code.
/// The rewriting is Nikaia (`tools/migrate_print_throws.nika`). The `.nika`
/// files named are read together: a failing `pub` function of one fails its
/// callers in the others, to the fixpoint. A Markdown block is read alone.
pub fn print_throws(named: &[PathBuf]) -> Result<i32> {
    use nikaia_compiler::migrate_print_throws as tool;
    let mut files = Vec::new();
    for path in named {
        match path.is_dir() {
            true => files_under(path, &mut files)?,
            false => files.push(path.clone()),
        }
    }
    let mut sources = Vec::new();
    for file in &files {
        let source = std::fs::read_to_string(file)
            .with_context(|| format!("cannot read {}", file.display()))?;
        sources.push(source);
    }
    let is_md = |file: &PathBuf| file.extension().is_some_and(|e| e == "md");
    let mut outside: Vec<String> = Vec::new();
    loop {
        let mut found: Vec<String> = Vec::new();
        for (file, source) in files.iter().zip(&sources) {
            if !is_md(file) {
                found.extend(tool::migrate_print_throws_exports(source, &outside));
            }
        }
        found.sort();
        found.dedup();
        if found == outside {
            break;
        }
        outside = found;
    }
    for (file, source) in files.iter().zip(&sources) {
        let migrated = match is_md(file) {
            true => tool::migrate_print_throws_markdown(source),
            false => tool::migrate_print_throws_nika(source, &outside),
        };
        if &migrated != source {
            std::fs::write(file, &migrated)
                .with_context(|| format!("cannot write {}", file.display()))?;
            println!("migrated {}", file.display());
        }
        // A printing lambda is left to its author (supervisor, 2026-11-07).
        let lambdas = match is_md(file) {
            true => tool::migrate_print_throws_markdown_lambdas(source),
            false => tool::migrate_print_throws_lambdas(source, &outside),
        };
        for line in lambdas {
            eprintln!(
                "{}:{line}: a printing lambda handed to a parameter that cannot fail; handle it or use a for loop",
                file.display()
            );
        }
    }
    Ok(0)
}

enum Package {
    /// Not a source or a test of a package: the file is read alone.
    None,
    /// The file without its `ref`, and where `keep` goes in that, in
    /// characters, read with the package's other files migrated alike.
    Keeps(String, Vec<i64>),
    Refused(PathBuf),
}

/// **A package's source is inferred with its neighbours**, as the checker
/// infers it: a call into another file of the package keeps what that file's
/// function keeps. Every file is read with its `ref` already dropped, as
/// `migrate_views3_nika` reads one alone.
///
/// **A package's test** (`tests/*.nika`) is read as `nikaia test` reads it: a
/// program of its own that reaches the package by its name, so a call into
/// the package keeps what the package's ledger says (#1213, v17's finding:
/// read alone, every call into it failed closed to `keep`).
fn keeps_in_package(file: &Path) -> Result<Package> {
    let layout = Layout::resolve(file);
    let src = layout.root.join("src");
    let tests = layout.root.join("tests");
    let canonical = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    let in_src = canonical.starts_with(src.canonicalize().unwrap_or(src.clone()));
    let in_tests = canonical.starts_with(tests.canonicalize().unwrap_or(tests.clone()));
    if !layout.in_project || !(in_src || in_tests) {
        return Ok(Package::None);
    }
    let manifest = crate::manifest::Manifest::read(&layout.root.join("nikaia.toml"))?;
    // Only a Nikaia dependency has a ledger the inference would need; a Rust
    // crate (`type = "rust"`, ADR-002 D1) has none to wait for (#3721).
    if manifest
        .dependencies()
        .values()
        .any(|dependency| !matches!(dependency, crate::manifest::Dependency::Rust(_)))
    {
        return Ok(Package::Refused(layout.root.clone()));
    }
    let left = nikaia_compiler::directories::directories_without_code(
        &manifest.file().directories,
        &layout.root,
    );
    let paths =
        nikaia_compiler::fmt::fmt_sources_under(&src, &left).map_err(crate::fmt::refusal)?;
    let mut texts = Vec::new();
    let mut units = Vec::new();
    for path in &paths {
        let written = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let text = nikaia_compiler::migrate_views3::migrate_views3_code(&written, &[], &[], &[]);
        match parse_unrefined(&text) {
            Ok(parsed) => units.push(parsed),
            Err(_) => return Ok(Package::None),
        }
        texts.push(text);
    }
    let mut refs: Vec<&mut Parsed> = units.iter_mut().collect();
    if crate::parser::complete_package(&mut refs).is_err() {
        return Ok(Package::None);
    }
    crate::text_tiers::refine_package(&mut refs, Default::default());
    drop(refs);
    let shared: Vec<&Parsed> = units.iter().collect();
    let (ledger, checked) = crate::contracts::infer_package_checked(&shared, std_ledger());
    if in_tests {
        let Some(name) = manifest.package_name() else {
            return Ok(Package::None);
        };
        let written = std::fs::read_to_string(file)
            .with_context(|| format!("cannot read {}", file.display()))?;
        let text = nikaia_compiler::migrate_views3::migrate_views3_code(&written, &[], &[], &[]);
        let Ok(parsed) = parse_to_ast(&text) else {
            return Ok(Package::None);
        };
        let mut library = std_ledger().clone();
        nikaia_compiler::ledger_ops::absorb_into(
            &mut library,
            Some(name),
            &Default::default(),
            &ledger,
        );
        let (own, mut checked) = crate::contracts::infer_package_checked(&[&parsed], &library);
        let bytes = keeps_of(&parsed, &own, &library, &checked.remove(0));
        let keep_at = characters(&text, &bytes);
        return Ok(Package::Keeps(text, keep_at));
    }
    let Some(at) = paths
        .iter()
        .position(|path| path.canonicalize().is_ok_and(|p| p == canonical))
    else {
        return Ok(Package::None);
    };
    let bytes = keeps_of(&units[at], &ledger, std_ledger(), &checked[at]);
    let keep_at = characters(&texts[at], &bytes);
    Ok(Package::Keeps(texts.swap_remove(at), keep_at))
}

/// Where `keep` goes in one file read alone (a Markdown block, a script), in
/// characters; nothing where it does not parse.
fn keeps_alone(source: &str) -> Vec<i64> {
    let Ok(parsed) = parse_to_ast(source) else {
        return Vec::new();
    };
    let (ledger, checked) = crate::contracts::infer_checked(&parsed);
    characters(source, &keeps_of(&parsed, &ledger, std_ledger(), &checked))
}

/// The byte offsets of the parameters the inference keeps and no mark says so.
fn keeps_of(
    parsed: &Parsed,
    own: &Ledger,
    library: &Ledger,
    checked: &crate::check::Checked,
) -> Vec<i64> {
    let own_methods = nikaia_compiler::ty::method_index(own);
    let library_methods = nikaia_compiler::ty::method_index(library);
    nikaia_compiler::migrate_views3::migrate_views3_keeps(
        &parsed.view(),
        own,
        library,
        &nikaia_compiler::keeps::KeepsIndexes {
            own: &own_methods,
            library: &library_methods,
        },
        &checked.methods,
        &mut |expr: &Expr| crate::emit::literal_expressions(parsed, expr),
        &checked.findings,
    )
}

/// Byte offsets as character indices, as the tool counts.
fn characters(source: &str, bytes: &[i64]) -> Vec<i64> {
    bytes
        .iter()
        .filter(|&&byte| (byte as usize) <= source.len())
        .map(|&byte| source[..byte as usize].chars().count() as i64)
        .collect()
}

/// Every `.nika` and `.md` file under `dir`, in name order, without `target/`
/// and the hidden directories.
fn files_under(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("cannot read {}", dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name == "target" || name.starts_with('.') {
                continue;
            }
            files_under(&path, files)?;
        } else if path
            .extension()
            .is_some_and(|e| e == EXTENSION || e == "md")
        {
            files.push(path);
        }
    }
    Ok(())
}
