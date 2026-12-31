//! Harper as a resident AmigaOS program.
//!
//!     Harper [DIALECT=<name>] [CX_POPKEY=<hot key>] [CX_PRIORITY=<n>]
//!            [CX_POPUP=YES|NO] [PORTNAME=<name>] [USERDICT=<file>] [QUIET]
//!     Harper BATCH=<file>
//!
//! Without BATCH it loads Harper's dictionary and rules once and stays:
//! an ARexx port (HARPER) takes the commands of `commands.rs`, the hot key
//! (ctrl alt h) checks the text on the clipboard, and a window lists what
//! was found. Started from Workbench, the same settings are read from the
//! icon's tool types. Ctrl-C, Exchange's Remove or the QUIT command end it.
//!
//! BATCH runs the commands in a file, one per line, and prints each with
//! its answer. It works on any system, which is how the answers on AmigaOS
//! are compared with those of another computer.

use std::io::Write;
use std::path::PathBuf;

use harper_core::Dialect;

mod commands;
mod engine;

#[cfg(target_os = "amigaos")]
mod amiga;

/// What `Version` shows, and the stack the Shell gives the program.
#[cfg(target_os = "amigaos")]
#[used]
static VERSION_COOKIE: &str = concat!("\0$VER: Harper ", env!("HARPER_PORT_VERSION"), " (", env!("HARPER_BUILD_DATE"), ") engine ", env!("CARGO_PKG_VERSION"), "\0");
#[cfg(target_os = "amigaos")]
#[used]
static STACK_COOKIE: &str = "\0$STACK: 1048576\0";

#[cfg_attr(not(target_os = "amigaos"), allow(dead_code))]
pub struct Options {
    pub dialect: Dialect,
    pub pop_key: String,
    pub priority: i8,
    pub pop_up: bool,
    pub port: String,
    pub user_dict: PathBuf,
    pub quiet: bool,
    pub batch: Option<String>,
}

pub const TEMPLATE: &str = "DIALECT/K,CX_POPKEY/K,CX_PRIORITY/N/K,CX_POPUP/K,PORTNAME/K,USERDICT/K,BATCH/K,QUIET/S";

impl Default for Options {
    fn default() -> Self {
        let user_dict = if cfg!(target_os = "amigaos") { "ENVARC:Harper/dictionary.txt" } else { "dictionary.txt" };
        Self { dialect: Dialect::American, pop_key: "ctrl alt h".into(), priority: 0, pop_up: false, port: "HARPER".into(), user_dict: user_dict.into(), quiet: false, batch: None }
    }
}

impl Options {
    /// One setting, as an icon's tool type or a `NAME=value` argument gives
    /// it. An unknown name or a bad value is an error with its text.
    fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let yes = |value: &str| !matches!(value.to_ascii_uppercase().as_str(), "NO" | "OFF" | "FALSE" | "0");
        match name.to_ascii_uppercase().as_str() {
            "DIALECT" => self.dialect = engine::dialect_named(value).ok_or(format!("unknown dialect {value}: American, British, Canadian, Australian or Indian"))?,
            "CX_POPKEY" => self.pop_key = value.to_string(),
            "CX_PRIORITY" => self.priority = value.trim().parse().map_err(|_| format!("CX_PRIORITY {value} is not a number from -128 to 127"))?,
            "CX_POPUP" => self.pop_up = yes(value),
            "PORTNAME" => self.port = value.to_ascii_uppercase(),
            "USERDICT" => self.user_dict = value.into(),
            "BATCH" => self.batch = Some(value.to_string()),
            "QUIET" => self.quiet = yes(value),
            _ => return Err(format!("unknown setting {name}")),
        }
        Ok(())
    }
}

/// The settings: the icon's tool types, then the Shell's arguments.
#[cfg(target_os = "amigaos")]
fn options() -> Result<Options, String> {
    use amigaos4::dos::args::Args;

    let mut options = Options::default();
    // Settings the icon does not have a tool type for are no error: other
    // programs put their own there.
    for tool_type in amigaos4::workbench::tool_types("PROGDIR:Harper") {
        let (name, value) = tool_type.split_once('=').unwrap_or((&tool_type, "YES"));
        let _ = options.set(name.trim(), value.trim());
    }
    // Started from Workbench there is no command line, and anything
    // printed would open a console window.
    if std::env::args().len() == 0 {
        options.quiet = true;
        return Ok(options);
    }
    let args = Args::from_command_line(TEMPLATE).map_err(|error| format!("{error}\n{TEMPLATE}"))?;
    for name in ["DIALECT", "CX_POPKEY", "CX_POPUP", "PORTNAME", "USERDICT", "BATCH"] {
        if let Ok(Some(value)) = args.text(name) {
            options.set(name, value)?;
        }
    }
    if let Ok(Some(priority)) = args.number("CX_PRIORITY") {
        options.set("CX_PRIORITY", &priority.to_string())?;
    }
    if args.switch("QUIET") == Ok(true) {
        options.quiet = true;
    }
    Ok(options)
}

/// The settings elsewhere: `NAME=value` arguments.
#[cfg(not(target_os = "amigaos"))]
fn options() -> Result<Options, String> {
    let mut options = Options::default();
    for argument in std::env::args().skip(1) {
        let (name, value) = argument.split_once('=').unwrap_or((&argument, "YES"));
        options.set(name, value)?;
    }
    Ok(options)
}

/// Run the commands of a file; print each with its answer.
fn batch(options: &Options, path: &str) -> i32 {
    let Ok(script) = std::fs::read(path) else {
        eprintln!("Harper: {path} could not be read");
        return 20;
    };
    let mut engine = engine::Engine::new(options.dialect, options.user_dict.clone());
    #[cfg(target_os = "amigaos")]
    let mut clipboard = amiga::SystemClipboard;
    #[cfg(not(target_os = "amigaos"))]
    let mut clipboard = commands::OwnClipboard::default();
    let mut out = Vec::new();
    for line in script.split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() || line.starts_with(b";") {
            continue;
        }
        let answer = commands::run(&mut engine, &mut clipboard, line);
        out.extend_from_slice(b"> ");
        out.extend_from_slice(line);
        out.extend_from_slice(format!("\nrc {}\n", answer.rc).as_bytes());
        if let Some(result) = &answer.result {
            out.extend_from_slice(b"= ");
            out.extend_from_slice(result);
            out.push(b'\n');
        }
        if answer.action == commands::Action::Quit {
            break;
        }
    }
    let _ = std::io::stdout().lock().write_all(&out);
    0
}

/// Ends the program. The crate's own library interfaces and classes are
/// given back first, so that no open counts stay behind.
fn end(code: i32) -> ! {
    #[cfg(target_os = "amigaos")]
    // SAFETY: called from main only, after every window, broker, ARexx host
    // and application registration has been dropped; Harper has no other
    // task.
    unsafe {
        amigaos4::library::close_own()
    };
    std::process::exit(code)
}

fn main() {
    let options = match options() {
        Ok(options) => options,
        Err(error) => {
            eprintln!("Harper: {error}");
            end(10);
        }
    };
    if let Some(path) = &options.batch {
        end(batch(&options, path));
    }
    #[cfg(target_os = "amigaos")]
    end(amiga::resident(&options));
    #[cfg(not(target_os = "amigaos"))]
    {
        eprintln!("Harper: the resident program is for AmigaOS; here only BATCH=<file> works");
        eprintln!("{TEMPLATE}");
        end(10);
    }
}
