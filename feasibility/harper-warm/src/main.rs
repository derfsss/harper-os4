//! Feasibility test: what a resident Harper would cost and save.
//!
//!     harper-warm <Markdown file>
//!
//! Times each start-up phase, then four checks of the same text with one
//! lint group, then a second lint group (what `harper-cli` makes per file).

use std::time::Instant;

use harper_core::linting::LintGroup;
use harper_core::spell::FstDictionary;
use harper_core::{Dialect, Document};

/// Free memory, where the system can tell.
fn free_memory() -> Option<u32> {
    #[cfg(target_os = "amigaos")]
    {
        Some(amigaos4::mem::avail(0))
    }
    #[cfg(not(target_os = "amigaos"))]
    {
        None
    }
}

fn lap(what: &str, since: &mut Instant) {
    println!("{:>8.3} s  {what}", since.elapsed().as_secs_f64());
    *since = Instant::now();
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: harper-warm <file>");
    let text = std::fs::read_to_string(&path).expect("the file could not be read");
    let free_before = free_memory();
    let start = Instant::now();
    let mut at = Instant::now();

    let dictionary = FstDictionary::curated();
    lap("dictionary", &mut at);
    let mut group = LintGroup::new_curated(dictionary.clone(), Dialect::American);
    lap("lint group", &mut at);

    for pass in 1..=4 {
        let document = Document::new_markdown_default(&text, dictionary.as_ref());
        lap(&format!("check {pass}: document"), &mut at);
        let lints: usize = group.organized_lints(&document).values().map(Vec::len).sum();
        lap(&format!("check {pass}: {lints} lints"), &mut at);
    }

    let mut second = LintGroup::new_curated(dictionary.clone(), Dialect::American);
    lap("second lint group", &mut at);
    let document = Document::new_markdown_default(&text, dictionary.as_ref());
    let lints: usize = second.organized_lints(&document).values().map(Vec::len).sum();
    lap(&format!("its first check: {lints} lints"), &mut at);

    println!("{:>8.3} s  in all", start.elapsed().as_secs_f64());
    if let (Some(before), Some(after)) = (free_before, free_memory()) {
        println!("memory in use by the engine: {} KB", (before.saturating_sub(after)) / 1024);
    }
}
