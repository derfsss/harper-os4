//! Harper's engine, kept loaded: one dictionary and one group of linters,
//! and the text that was checked last with what was found in it.

use std::path::PathBuf;
use std::sync::Arc;

use harper_core::linting::{LintGroup, Suggestion};
use harper_core::spell::{FstDictionary, MergedDictionary, MutableDictionary};
use harper_core::{remove_overlaps_map, Dialect, DictWordMetadata, Document, Span};

/// One thing Harper found.
pub struct Finding {
    /// 1-based, counted in characters.
    pub line: usize,
    pub column: usize,
    pub span: Span<char>,
    /// The rule that found it ("SpellCheck").
    pub rule: String,
    /// Its kind ("Spelling").
    pub kind: String,
    pub message: String,
    pub suggestions: Vec<Suggestion>,
}

/// Why a request could not be met.
pub type Refused = &'static str;

pub struct Engine {
    curated: Arc<FstDictionary>,
    user_dict_path: PathBuf,
    dictionary: Arc<MergedDictionary>,
    group: LintGroup,
    dialect: Dialect,
    /// The text checked last, and where it came from.
    source: Vec<char>,
    name: String,
    markdown: bool,
    /// It was not UTF-8 and was read as ISO 8859-1: written back the same.
    latin1: bool,
    findings: Vec<Finding>,
}

/// Bytes as text: UTF-8, else ISO 8859-1 (what AmigaOS editors save and
/// what the clipboard holds). True when it was read as ISO 8859-1.
pub fn text_from_bytes(bytes: Vec<u8>) -> (String, bool) {
    match String::from_utf8(bytes) {
        Ok(text) => {
            let ascii = text.is_ascii();
            (text, ascii)
        }
        Err(err) => (err.into_bytes().iter().map(|&b| b as char).collect(), true),
    }
}

/// Text for AmigaOS: ISO 8859-1 where that has the character, else the
/// nearest ASCII, else `?`. The same table as harper-cli's console output.
pub fn amiga_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\0'..='\x7f' => out.push(c as u8),
            '\u{a0}'..='\u{ff}' => out.push(c as u32 as u8),
            '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{2032}' | '\u{2b9}' => out.push(b'\''),
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{2033}' => out.push(b'"'),
            '\u{2010}'..='\u{2015}' | '\u{2212}' | '\u{2500}' => out.push(b'-'),
            '\u{2026}' => out.extend_from_slice(b"..."),
            '\u{2192}' => out.extend_from_slice(b"->"),
            '\u{2190}' => out.extend_from_slice(b"<-"),
            '\u{2194}' => out.extend_from_slice(b"<->"),
            '\u{2022}' => out.push(0xb7),
            '\u{2002}'..='\u{200a}' | '\u{202f}' => out.push(b' '),
            '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}' | '\u{fe00}'..='\u{fe0f}' => {}
            _ => out.push(b'?'),
        }
    }
    out
}

/// A dialect by name ("British", "british", "GB").
pub fn dialect_named(name: &str) -> Option<Dialect> {
    match name.to_ascii_lowercase().as_str() {
        "american" | "us" => Some(Dialect::American),
        "british" | "gb" | "uk" => Some(Dialect::British),
        "canadian" | "ca" => Some(Dialect::Canadian),
        "australian" | "au" => Some(Dialect::Australian),
        "indian" | "in" => Some(Dialect::Indian),
        _ => None,
    }
}

fn load_user_dict(path: &PathBuf) -> Option<MutableDictionary> {
    let (text, _) = text_from_bytes(std::fs::read(path).ok()?);
    let mut dictionary = MutableDictionary::new();
    dictionary.extend_words(
        text.lines().map(str::trim).filter(|line| !line.is_empty()).map(|line| (line.chars().collect::<Vec<_>>(), DictWordMetadata::default())),
    );
    Some(dictionary)
}

fn merged(curated: &Arc<FstDictionary>, user_dict_path: &PathBuf) -> Arc<MergedDictionary> {
    let mut dictionary = MergedDictionary::new();
    dictionary.add_dictionary(curated.clone());
    if let Some(user) = load_user_dict(user_dict_path) {
        dictionary.add_dictionary(Arc::new(user));
    }
    Arc::new(dictionary)
}

impl Engine {
    /// Loads the dictionary and makes the linters: the slow part.
    pub fn new(dialect: Dialect, user_dict_path: PathBuf) -> Self {
        let curated = FstDictionary::curated();
        let dictionary = merged(&curated, &user_dict_path);
        let group = LintGroup::new_curated(dictionary.clone(), dialect);
        Self { curated, user_dict_path, dictionary, group, dialect, source: Vec::new(), name: String::new(), markdown: false, latin1: true, findings: Vec::new() }
    }

    pub fn dialect(&self) -> Dialect {
        self.dialect
    }

    /// Another dialect: new linters, and the last text checked again.
    pub fn set_dialect(&mut self, dialect: Dialect) {
        if dialect != self.dialect {
            self.dialect = dialect;
            self.group = LintGroup::new_curated(self.dictionary.clone(), dialect);
            self.relint();
        }
    }

    /// Check `bytes`; `name` says where they came from. A file is UTF-8 or
    /// ISO 8859-1; text from the clipboard or a command is always ISO
    /// 8859-1 (`latin1`). Returns the number of findings.
    pub fn check(&mut self, name: &str, bytes: Vec<u8>, markdown: bool, latin1: bool) -> usize {
        let (text, latin1) = if latin1 { (bytes.iter().map(|&b| b as char).collect(), true) } else { text_from_bytes(bytes) };
        self.source = text.chars().collect();
        self.name = name.to_string();
        self.markdown = markdown;
        self.latin1 = latin1;
        self.relint()
    }

    fn relint(&mut self) -> usize {
        let text: String = self.source.iter().collect();
        let document = if self.markdown {
            Document::new_markdown_default(&text, self.dictionary.as_ref())
        } else {
            Document::new_plain_english(&text, self.dictionary.as_ref())
        };
        // As harper-cli: by rule, then without the overlapping ones.
        let mut by_rule = self.group.organized_lints(&document);
        remove_overlaps_map(&mut by_rule);
        let mut findings = Vec::new();
        for (rule, lints) in by_rule {
            for lint in lints {
                let before = &self.source[..lint.span.start.min(self.source.len())];
                findings.push(Finding {
                    line: before.iter().filter(|&&c| c == '\n').count() + 1,
                    column: before.iter().rev().take_while(|&&c| c != '\n').count() + 1,
                    span: lint.span,
                    rule: rule.clone(),
                    kind: lint.lint_kind.to_string_key(),
                    message: lint.message,
                    suggestions: lint.suggestions,
                });
            }
        }
        findings.sort_by(|a, b| (a.span.start, a.span.end, &a.rule).cmp(&(b.span.start, b.span.end, &b.rule)));
        self.findings = findings;
        self.findings.len()
    }

    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// Where the checked text came from.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Finding `n`, counted from 1.
    pub fn finding(&self, n: usize) -> Result<&Finding, Refused> {
        n.checked_sub(1).and_then(|k| self.findings.get(k)).ok_or("no such finding")
    }

    /// The text a finding is about.
    pub fn matched(&self, finding: &Finding) -> String {
        self.source[finding.span.start.min(self.source.len())..finding.span.end.min(self.source.len())].iter().collect()
    }

    /// Change the text as suggestion `k` of finding `n` says (both counted
    /// from 1), then check it again. Returns the new number of findings.
    pub fn apply(&mut self, n: usize, k: usize) -> Result<usize, Refused> {
        let finding = self.finding(n)?;
        let suggestion = k.checked_sub(1).and_then(|k| finding.suggestions.get(k)).ok_or("no such suggestion")?.clone();
        let span = finding.span;
        if span.end > self.source.len() || span.start > span.end {
            return Err("the finding is outside the text");
        }
        suggestion.apply(span, &mut self.source);
        Ok(self.relint())
    }

    /// The text as it is now.
    pub fn text(&self) -> String {
        self.source.iter().collect()
    }

    /// The text as bytes in the encoding it came in.
    pub fn text_bytes(&self) -> Vec<u8> {
        let text = self.text();
        if self.latin1 { amiga_bytes(&text) } else { text.into_bytes() }
    }

    /// Add a word to the user dictionary file and check the text again.
    pub fn add_word(&mut self, word: &str) -> Result<usize, Refused> {
        let word = word.trim();
        if word.is_empty() || word.chars().any(char::is_whitespace) {
            return Err("one word, without spaces");
        }
        let mut lines = match std::fs::read(&self.user_dict_path) {
            Ok(bytes) => text_from_bytes(bytes).0,
            Err(_) => String::new(),
        };
        if !lines.lines().any(|line| line.trim() == word) {
            if !lines.is_empty() && !lines.ends_with('\n') {
                lines.push('\n');
            }
            lines.push_str(word);
            lines.push('\n');
            if let Some(parent) = self.user_dict_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(&self.user_dict_path, lines).map_err(|_| "the user dictionary could not be written")?;
        }
        self.dictionary = merged(&self.curated, &self.user_dict_path);
        self.group = LintGroup::new_curated(self.dictionary.clone(), self.dialect);
        Ok(self.relint())
    }
}

/// A suggestion as the commands give it.
pub fn suggestion_text(suggestion: &Suggestion) -> String {
    match suggestion {
        Suggestion::ReplaceWith(with) => format!("REPLACE {}", with.iter().collect::<String>()),
        Suggestion::InsertAfter(with) => format!("INSERT {}", with.iter().collect::<String>()),
        Suggestion::Remove => "REMOVE".to_string(),
    }
}

/// A finding for a program: fields with a tab between them. Where it starts
/// (from 0) and how long it is in characters of the text, line, column,
/// rule, kind, message, then each suggestion.
pub fn finding_fields(finding: &Finding) -> String {
    let clean = |text: &str| text.replace(['\t', '\n', '\r'], " ");
    let mut line = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}",
        finding.span.start,
        finding.span.end.saturating_sub(finding.span.start),
        finding.line,
        finding.column,
        finding.rule,
        finding.kind,
        clean(&finding.message)
    );
    for suggestion in &finding.suggestions {
        line.push('\t');
        line.push_str(&clean(&suggestion_text(suggestion)));
    }
    line
}

/// A finding on one line, for a list or a report.
pub fn finding_line(engine: &Engine, finding: &Finding) -> String {
    let mut line = format!("{}:{}: {}: {}", finding.line, finding.column, finding.kind, finding.message);
    if !finding.suggestions.is_empty() {
        let all: Vec<String> = finding
            .suggestions
            .iter()
            .map(|s| match s {
                Suggestion::ReplaceWith(with) => format!("\"{}\"", with.iter().collect::<String>()),
                Suggestion::InsertAfter(with) => format!("insert \"{}\"", with.iter().collect::<String>()),
                Suggestion::Remove => "remove".to_string(),
            })
            .collect();
        line.push_str(&format!(" [\"{}\" -> {}]", engine.matched(finding), all.join(", ")));
    }
    // One line whatever the message holds.
    line.replace(['\n', '\r'], " ")
}
