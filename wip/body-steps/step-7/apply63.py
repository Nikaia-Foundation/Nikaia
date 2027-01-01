import sys,shutil; H=sys.path[0]; from edl import F
R=sys.argv[1]; C=R+'/crates/nikaia-compiler/src/'; N=R+'/crates/nikaia/src/'
shutil.copy(H+'/g.nika',C+'parser_grammar.nika')
for f in ('parser_rows','rows_bodies','rows_file'): shutil.copy(f'{H}/{f}.nika',C)
f=F(C+'rows_print.nika')
f.r("	text: String?,\n	start: i64,","	text: String?,\n	/// The construct and its step, where it is not covered yet.\n	construct: String?,\n	start: i64,")
f.r("			text: text,\n			start: row.at.start as i64,","			text: text,\n			construct: null,\n			start: row.at.start as i64,")
f.r("		out.push_str(f\" at {row.start}..{row.end}\")","		match row.construct {\n			null => {}\n			said => out.push_str(f\" {said}\")\n		}\n		out.push_str(f\" at {row.start}..{row.end}\")")
f.r("		rows.push(\n			f\"{{\\\"row","		let construct = match row.construct {\n			null => \"null\"\n			said => project_check_json(said)\n		}\n		rows.push(\n			f\"{{\\\"row")
f.r('\\"text\\": {text}, \\"start','\\"text\\": {text}, \\"construct\\": {construct}, \\"start')
f.r('\\"text\\": \\"a\\", \\"start','\\"text\\": \\"a\\", \\"construct\\": null, \\"start'); f.w()
f=F(C+'project_check.nika')
f.r("constructs (#3666), reuse (#4762)","constructs (#3666), rows (#6161), reuse (#4762)")
f.r("	constructs: bool,\n	reuse: bool,","	constructs: bool,\n	rows: bool,\n	reuse: bool,")
f.r('		("constructs", constructs),\n','		("constructs", constructs),\n		("rows", rows),\n')
f.r("`constructs`, `terminates`","`constructs`, `rows`, `terminates`"); f.w()
f=F(N+'main.rs')
f.r("    /// Print each syntax construct the file uses, as the parser read it:","""    /// Print the rows the parser writes for each body of the file
    /// (ADR-body-steps-v1 D1). `--rows=COLUMN` shows that one cell of every
    /// row, open or filled; with `--json` the rows are written for tools.
    #[arg(long, global = true, num_args = 0..=1, require_equals = true, default_missing_value = "", value_name = "COLUMN")]
    pub rows: Option<std::string::String>,

    /// Print each syntax construct the file uses, as the parser read it:""")
f.r('        ("--constructs", args.constructs),','        ("--constructs", args.constructs),\n        ("--rows", args.rows.is_some()),')
f.r("        constructs: args.constructs,","        constructs: args.constructs,\n        rows: rows_asked(args),",2)
f.r("/// The reports the command line asked a build for.","""/// What `--rows` shows, handed to the report as `rows_report` reads it: the
/// format and the column, split by `\\u{1f}`; `false` where it is not asked.
fn rows_asked(args: &Cli) -> bool {
    let Some(column) = &args.rows else {
        return false;
    };
    let _ = project::ROWS_ASKED.set(std::format!(
        "{}\\u{1f}{column}",
        if args.json { "json" } else { "text" },
    ));
    true
}

/// The reports the command line asked a build for.""")
f.w()
f=F(N+'project.rs')
f.r("    /// #3666's report: each syntax construct a file uses, with its line.","    /// #6161's `check --rows`: the rows of each body; what it shows is\n    /// [`ROWS_ASKED`].\n    pub rows: bool,\n    /// #3666's report: each syntax construct a file uses, with its line.")
f.r("/// The folder `check --walk` writes into: set once","/// The format and the column of `--rows`, as `rows_report` reads them: set as\n/// [`RACES_ASKED`] is.\npub static ROWS_ASKED: std::sync::OnceLock<std::string::String> = std::sync::OnceLock::new();\n\n/// The folder `check --walk` writes into: set once")
f.r("            self.constructs,\n            self.reuse,","            self.constructs,\n            self.rows,\n            self.reuse,")
f.r("            // What the check's walk recorded, handed through as it is\n            // (ADR-views-v5 D39","            // The rows the parser writes (#6161).\n            \"rows\" => nikaia_compiler::rows_report(\n                &unit.source,\n                ROWS_ASKED.get().map_or(\"text\", |asked| asked.as_str()),\n            ),\n            // What the check's walk recorded, handed through as it is\n            // (ADR-views-v5 D39")
f.w()
