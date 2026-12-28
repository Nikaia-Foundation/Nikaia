//! `std::cli` - the command line.

// What is Nikaia already (#2637), `runtime/cli.nika`.
use crate::runtime::cli::an;
pub use crate::runtime::{Args, Interface, Kind, Param, Stop, args, help, usage};

/// The words, sorted into the parameters, before any is converted.
pub struct Words {
    interface: &'static Interface<'static, 'static>,
    program: String,
    positional: Vec<String>,
    /// By parameter: the word an option was given, the last one where it was
    /// given twice.
    named: Vec<Option<String>>,
}

impl Words {
    /// The words the program was started with, read into `interface`'s
    /// parameters. `--help` prints the help and ends the program with status
    /// 0; a wrong word prints one line and the usage to standard error and
    /// ends it with status 2 (ADR-cli-v1 D4, D5).
    pub fn read(interface: &'static Interface<'static, 'static>) -> Words {
        let mut args = std::env::args();
        let program = args.next().unwrap_or_default();
        let program = std::path::Path::new(&program)
            .file_name()
            .map_or(program.clone(), |name| name.to_string_lossy().into_owned());
        match Words::sort(interface, program.clone(), args) {
            Ok(words) => words,
            Err(Stop::Help) => {
                crate::io::out_point();
                print!("{}", help(interface, &program));
                std::process::exit(0)
            }
            Err(Stop::Wrong(line)) => stop(interface, &program, &line),
        }
    }

    /// The words sorted into the parameters: D1's rules, and the counts.
    pub fn sort(
        interface: &'static Interface<'static, 'static>,
        program: String,
        args: impl Iterator<Item = String>,
    ) -> Result<Words, Stop> {
        let params = interface.params;
        let mut named: Vec<Option<String>> = vec![None; params.len()];
        let mut positional = Vec::new();
        let mut ended = false;
        let mut args = args.peekable();
        while let Some(word) = args.next() {
            if ended {
                positional.push(word);
                continue;
            }
            if word == "--" {
                ended = true;
                continue;
            }
            if word == "--help" || word == "-h" {
                return Err(Stop::Help);
            }
            if let Some(rest) = word.strip_prefix("--") {
                let (name, given) = match rest.split_once('=') {
                    Some((name, value)) => (name, Some(value.to_string())),
                    None => (rest, None),
                };
                let Some(at) = params.iter().position(|p| {
                    matches!(p.kind, Kind::Option | Kind::Flag) && p.name.replace('_', "-") == name
                }) else {
                    return Err(Stop::Wrong(format!("`--{name}` names no option.").into()));
                };
                let value = match (given, params[at].kind) {
                    (Some(value), _) => value,
                    (None, Kind::Flag) => "true".to_string(),
                    (None, _) => match args.next() {
                        Some(value) => value,
                        None => {
                            return Err(Stop::Wrong(
                                format!("`--{name}` needs a value: {}.", an(params[at].ty)).into(),
                            ));
                        }
                    },
                };
                named[at] = Some(value);
                continue;
            }
            // `-` and a digit is a value; another word that starts with `-`
            // would be a short flag, which no parameter is.
            if word.len() > 1
                && word.starts_with('-')
                && !word[1..].starts_with(|c: char| c.is_ascii_digit())
            {
                return Err(Stop::Wrong(format!("`{word}` names no option.").into()));
            }
            positional.push(word);
        }
        let subjects: Vec<&Param> = params.iter().filter(|p| p.kind == Kind::Subject).collect();
        if let Some(missing) = subjects.get(positional.len()) {
            return Err(Stop::Wrong(
                format!(
                    "`{}` is missing: the program takes {} there.",
                    missing.name,
                    an(missing.ty)
                )
                .into(),
            ));
        }
        let places = params
            .iter()
            .filter(|p| matches!(p.kind, Kind::Subject | Kind::Maybe))
            .count();
        if positional.len() > places && !params.iter().any(|p| p.kind == Kind::Rest) {
            return Err(Stop::Wrong(
                format!("`{}` is one word too many.", positional[places]).into(),
            ));
        }
        Ok(Words {
            interface,
            program,
            positional,
            named,
        })
    }

    /// The `at`-th subject, converted.
    pub fn subject<T: Word>(&self, at: usize) -> T {
        let param = self.subject_param(at);
        self.converted(&self.positional[at], param.name, param.ty)
    }

    /// The `at`-th subject, a `T?`, converted, or nothing where it was left
    /// out.
    pub fn maybe<T: Word>(&self, at: usize) -> Option<T> {
        let param = self.subject_param(at);
        let word = self.positional.get(at)?;
        let ty = param.ty.strip_suffix('?').unwrap_or(param.ty);
        Some(self.converted(word, param.name, ty))
    }

    /// Every positional word from `from` on, each converted, as a block's
    /// list (#490).
    pub fn rest<T: Word>(&self, from: usize) -> crate::block::List<T> {
        let param = self.subject_param(from);
        let item = param
            .ty
            .strip_prefix("Vec[")
            .and_then(|t| t.strip_suffix(']'))
            .unwrap_or(param.ty);
        self.positional
            .iter()
            .skip(from)
            .map(|word| self.converted(word, param.name, item))
            .collect()
    }

    /// The option at parameter `at`, converted, or nothing where it was left
    /// out.
    pub fn option<T: Word>(&self, at: usize) -> Option<T> {
        let param = &self.interface.params[at];
        let word = self.named[at].as_ref()?;
        let shown = format!("--{}", param.name.replace('_', "-"));
        Some(self.converted(word, &shown, param.ty))
    }

    /// **A precondition of `main` that does not hold** (ADR-cli-v1 D4): the
    /// claim as written, with where it came from, and the values given.
    pub fn breach(&self, claim: &str, operands: &[(&str, Option<String>)]) -> ! {
        let values: Vec<String> = operands
            .iter()
            .map(|(name, value)| match value {
                Some(value) => format!("`{name}` is {value}"),
                None => format!("`{name}`"),
            })
            .collect();
        let line = format!(
            "{}, which breaks `main`'s precondition {claim}.",
            values.join(" and ")
        );
        stop(self.interface, &self.program, &line)
    }

    fn subject_param(&self, at: usize) -> &'static Param<'static, 'static, 'static, 'static> {
        self.interface
            .params
            .iter()
            .filter(|p| matches!(p.kind, Kind::Subject | Kind::Maybe | Kind::Rest))
            .nth(at)
            .expect("the lowering asks for a subject `main` has")
    }

    fn converted<T: Word>(&self, word: &str, name: &str, ty: &str) -> T {
        match T::from_word(word) {
            Some(value) => value,
            None => stop(
                self.interface,
                &self.program,
                &format!("`{name}` is {}, and `{word}` is not one.", an(ty)),
            ),
        }
    }
}

/// The line, the usage, status 2.
fn stop(interface: &Interface, program: &str, line: &str) -> ! {
    crate::io::out_point();
    eprintln!("error: {line}");
    eprintln!("{}", usage(interface, program));
    eprintln!("For more, try `{program} --help`.");
    std::process::exit(2)
}

/// **What a word can be** (ADR-cli-v1 D2): a number in the shape `std` reads one
/// from text (Part III 17.1) that fits its type, `true` or `false`, or the
/// word itself.
pub trait Word: Sized {
    fn from_word(word: &str) -> Option<Self>;
}

/// An optional sign and decimal digits, as `text::parse_i64` reads them; an
/// unsigned type takes no `-`.
fn whole(word: &str, signed: bool) -> Option<i128> {
    let (negative, digits) = match word.as_bytes().first() {
        Some(b'-') if signed => (true, &word[1..]),
        Some(b'+') => (false, &word[1..]),
        _ => (false, word),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut value: i128 = 0;
    for b in digits.bytes() {
        value = value.checked_mul(10)?.checked_sub(i128::from(b - b'0'))?;
    }
    if negative {
        Some(value)
    } else {
        value.checked_neg()
    }
}

macro_rules! whole_word {
    ($($t:ty: $signed:expr),*) => {$(
        impl Word for $t {
            fn from_word(word: &str) -> Option<Self> {
                <$t>::try_from(whole(word, $signed)?).ok()
            }
        }
    )*};
}

whole_word!(i8: true, i16: true, i32: true, i64: true, i128: true, isize: true,
    u8: false, u16: false, u32: false, u64: false, usize: false);

impl Word for u128 {
    fn from_word(word: &str) -> Option<Self> {
        let digits = word.strip_prefix('+').unwrap_or(word);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        digits.parse().ok()
    }
}

impl Word for f64 {
    fn from_word(word: &str) -> Option<Self> {
        crate::text::parse_f64(word)
    }
}

impl Word for bool {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    }
}

impl Word for String {
    fn from_word(word: &str) -> Option<Self> {
        Some(word.to_string())
    }
}

/// A word taken as a block's text (#490), the `String` of a program.
impl Word for crate::block::Text {
    fn from_word(word: &str) -> Option<Self> {
        Some(crate::block::Text::from(word))
    }
}

impl<T: Word> Word for Option<T> {
    fn from_word(word: &str) -> Option<Self> {
        T::from_word(word).map(Some)
    }
}
