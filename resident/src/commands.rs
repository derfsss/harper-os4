//! The commands Harper answers, whoever sends them: an ARexx script, the
//! window, or a batch file (which is how the same commands are run on
//! another computer to compare the answers).

use crate::engine::{amiga_bytes, dialect_named, finding_fields, finding_line, suggestion_text, Engine};

/// ARexx's return codes.
pub const RC_OK: i32 = 0;
pub const RC_WARN: i32 = 5;
pub const RC_ERROR: i32 = 10;

/// The clipboard, wherever the program runs.
pub trait Clipboard {
    fn read(&mut self) -> Option<Vec<u8>>;
    fn write(&mut self, text: &[u8]) -> bool;
}

/// A clipboard of the program's own, where there is no system one.
#[cfg_attr(target_os = "amigaos", allow(dead_code))]
#[derive(Default)]
pub struct OwnClipboard(Option<Vec<u8>>);

impl Clipboard for OwnClipboard {
    fn read(&mut self) -> Option<Vec<u8>> {
        self.0.clone()
    }
    fn write(&mut self, text: &[u8]) -> bool {
        self.0 = Some(text.to_vec());
        true
    }
}

/// What the program does besides answering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    /// The findings changed: a window shows them again.
    Changed,
    Show,
    Hide,
    Quit,
}

/// An answer: the return code and, with 0, the result as bytes for AmigaOS.
pub struct Answer {
    pub rc: i32,
    pub result: Option<Vec<u8>>,
    pub action: Action,
}

fn ok(text: impl AsRef<str>, action: Action) -> Answer {
    Answer { rc: RC_OK, result: Some(amiga_bytes(text.as_ref())), action }
}

fn failed(rc: i32) -> Answer {
    Answer { rc, result: None, action: Action::None }
}

pub const COMMANDS: &str = "ADDWORD APPLY CHECK CHECKCLIP CHECKTEXT COUNT DIALECT FINDING FINDINGS HELP HIDE MATCH QUIT REPORT SAVE SHOW SUGGESTION TEXT TOCLIP VERSION";

pub fn version() -> String {
    format!("Harper {} ({}) engine {}", env!("HARPER_PORT_VERSION"), env!("HARPER_BUILD_DATE"), env!("CARGO_PKG_VERSION"))
}

/// A file name as a command gives it: quotes around it are optional.
fn file_argument(rest: &str) -> &str {
    let rest = rest.trim();
    rest.strip_prefix('"').and_then(|r| r.strip_suffix('"')).unwrap_or(rest)
}

fn is_markdown(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

/// One or two numbers counted from 1; the second is 1 when left out.
fn numbers(rest: &str) -> Option<(usize, usize)> {
    let mut parts = rest.split_whitespace();
    let n = parts.next()?.parse().ok()?;
    let k = match parts.next() {
        Some(k) => k.parse().ok()?,
        None => 1,
    };
    parts.next().is_none().then_some((n, k))
}

/// Check a file; `None` if it cannot be read.
pub fn check_file(engine: &mut Engine, path: &str) -> Option<usize> {
    let bytes = std::fs::read(path).ok()?;
    Some(engine.check(path, bytes, is_markdown(path), false))
}

/// Check the text on the clipboard; `None` if it holds none.
pub fn check_clipboard(engine: &mut Engine, clipboard: &mut dyn Clipboard) -> Option<usize> {
    let bytes = clipboard.read()?;
    Some(engine.check("the clipboard", bytes, false, true))
}

/// All findings, one per line.
pub fn report(engine: &Engine) -> String {
    let mut out = String::new();
    for finding in engine.findings() {
        out.push_str(&format!("{}:{}\n", engine.name(), finding_line(engine, finding)));
    }
    out
}

/// Run one command line. `line` is ISO 8859-1 bytes, as ARexx sends it.
pub fn run(engine: &mut Engine, clipboard: &mut dyn Clipboard, line: &[u8]) -> Answer {
    let line: String = line.iter().map(|&b| b as char).collect();
    let line = line.trim();
    let (verb, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let count = |n: usize| ok(n.to_string(), Action::Changed);
    match verb.to_ascii_uppercase().as_str() {
        "VERSION" => ok(version(), Action::None),
        "HELP" => ok(COMMANDS, Action::None),
        "DIALECT" => {
            if !rest.trim().is_empty() {
                let Some(dialect) = dialect_named(rest.trim()) else { return failed(RC_ERROR) };
                engine.set_dialect(dialect);
                return ok(engine.dialect().to_string(), Action::Changed);
            }
            ok(engine.dialect().to_string(), Action::None)
        }
        "CHECK" => match check_file(engine, file_argument(rest)) {
            Some(n) => count(n),
            None => failed(RC_ERROR),
        },
        "CHECKTEXT" => count(engine.check("the text", rest.chars().map(|c| c as u32 as u8).collect(), false, true)),
        "CHECKCLIP" => match check_clipboard(engine, clipboard) {
            Some(n) => count(n),
            None => failed(RC_WARN),
        },
        "COUNT" => ok(engine.findings().len().to_string(), Action::None),
        "FINDING" => match numbers(rest).map(|(n, _)| engine.finding(n)) {
            Some(Ok(f)) => ok(
                format!("{} {} {} {} {} {} {}", f.line, f.column, f.span.end.saturating_sub(f.span.start), f.rule, f.kind, f.suggestions.len(), f.message.replace(['\n', '\r'], " ")),
                Action::None,
            ),
            _ => failed(RC_ERROR),
        },
        "MATCH" => match numbers(rest).map(|(n, _)| engine.finding(n)) {
            Some(Ok(f)) => ok(engine.matched(f), Action::None),
            _ => failed(RC_ERROR),
        },
        "SUGGESTION" => match numbers(rest).map(|(n, k)| engine.finding(n).map(|f| k.checked_sub(1).and_then(|k| f.suggestions.get(k)))) {
            Some(Ok(Some(s))) => ok(suggestion_text(s), Action::None),
            Some(Ok(None)) => failed(RC_WARN),
            _ => failed(RC_ERROR),
        },
        "APPLY" => match numbers(rest).map(|(n, k)| engine.apply(n, k)) {
            Some(Ok(n)) => count(n),
            _ => failed(RC_ERROR),
        },
        "TEXT" => {
            let bytes = amiga_bytes(&engine.text());
            // An ARexx string holds 65535 bytes.
            if bytes.len() > 65000 {
                return failed(RC_ERROR);
            }
            Answer { rc: RC_OK, result: Some(bytes), action: Action::None }
        }
        "SAVE" => match std::fs::write(file_argument(rest), engine.text_bytes()) {
            Ok(()) if !rest.trim().is_empty() => ok("", Action::None),
            _ => failed(RC_ERROR),
        },
        "TOCLIP" => {
            if clipboard.write(&amiga_bytes(&engine.text())) {
                ok("", Action::None)
            } else {
                failed(RC_ERROR)
            }
        }
        "REPORT" => match std::fs::write(file_argument(rest), amiga_bytes(&report(engine))) {
            Ok(()) if !rest.trim().is_empty() => ok(engine.findings().len().to_string(), Action::None),
            _ => failed(RC_ERROR),
        },
        // For a program: UTF-8, so that a suggestion's text is exact.
        "FINDINGS" => {
            let all: String = engine.findings().iter().map(|f| finding_fields(f) + "\n").collect();
            match std::fs::write(file_argument(rest), all) {
                Ok(()) if !rest.trim().is_empty() => ok(engine.findings().len().to_string(), Action::None),
                _ => failed(RC_ERROR),
            }
        }
        "ADDWORD" => match engine.add_word(rest) {
            Ok(n) => count(n),
            Err(_) => failed(RC_ERROR),
        },
        "SHOW" => ok("", Action::Show),
        "HIDE" => ok("", Action::Hide),
        "QUIT" => ok("", Action::Quit),
        _ => failed(RC_ERROR),
    }
}
