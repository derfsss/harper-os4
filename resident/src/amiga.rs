//! Harper resident on AmigaOS: the engine stays loaded and is reached
//! through an ARexx port, a commodity's hot key and a window.

use amigaos4::application::{Application, Event as AppEvent, Notification, RegisterOptions};
use amigaos4::commodities::{Broker, BrokerSpec, Event as CxEvent};
use amigaos4::intuition::PubScreen;
use amigaos4::reaction::{Event as WinEvent, Gadget, Layout, Window, WindowSpec};
use amigaos4::rexx::Host;
use amigaos4::signal::Cancel;
use amigaos4::AmigaError;

use crate::commands::{self, Action, Clipboard};
use crate::engine::{amiga_bytes, finding_line, Engine};
use crate::Options;

/// The system clipboard, through textclip.library.
pub struct SystemClipboard;

impl Clipboard for SystemClipboard {
    fn read(&mut self) -> Option<Vec<u8>> {
        amigaos4::clipboard::read_text().ok().flatten()
    }
    fn write(&mut self, text: &[u8]) -> bool {
        amigaos4::clipboard::write_text(text).is_ok()
    }
}

// The window's gadgets.
const LIST: u16 = 1;
const CHECK_CLIPBOARD: u16 = 10;
const APPLY: u16 = 11;
const COPY_TEXT: u16 = 12;
const ADD_WORD: u16 = 13;
const HIDE: u16 = 14;
const HOT_KEY: i32 = 1;

/// Text for a gadget or a title: the crate hands a `str`'s bytes to the
/// system as they are, and the system reads ISO 8859-1, so only ASCII is
/// the same in both.
fn gadget_text(text: &str) -> String {
    amiga_bytes(text).iter().map(|&b| if b.is_ascii() && b >= 0x20 { b as char } else { '?' }).collect()
}

struct Resident {
    engine: Engine,
    clipboard: SystemClipboard,
    host: Host,
    broker: Broker,
    application: Option<Application>,
    quiet: bool,
}

/// What the event loop does next.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Next {
    Stay,
    /// The findings changed.
    Refresh,
    Show,
    Hide,
    Quit,
}

impl Resident {
    fn say(&self, text: &str) {
        if !self.quiet {
            println!("Harper: {text}");
        }
    }

    /// A pop-up message, where a notification server runs.
    fn notify(&self, text: &str) {
        if let Some(application) = &self.application {
            let text = gadget_text(text);
            let _ = application.notify(&Notification { title: Some("Harper"), text: Some(&text), ..Default::default() });
        }
    }

    fn summary(&self) -> String {
        let n = self.engine.findings().len();
        match (n, self.engine.name()) {
            (_, "") => "nothing checked yet".to_string(),
            (0, name) => format!("no findings in {name}"),
            (1, name) => format!("1 finding in {name}"),
            (n, name) => format!("{n} findings in {name}"),
        }
    }

    /// The hot key and the window's button: check what is on the clipboard.
    fn check_clipboard(&mut self) -> Next {
        match commands::check_clipboard(&mut self.engine, &mut self.clipboard) {
            Some(_) => {
                self.notify(&self.summary());
                Next::Show
            }
            None => {
                self.notify("There is no text on the clipboard");
                Next::Stay
            }
        }
    }

    /// Answer what arrived at the ARexx port, the commodity and the
    /// application port. The strongest request wins.
    fn pump(&mut self) -> Next {
        let mut next = Next::Stay;
        let mut want = |new: Next| {
            let rank = |n: Next| match n {
                Next::Stay => 0,
                Next::Refresh => 1,
                Next::Hide => 2,
                Next::Show => 3,
                Next::Quit => 4,
            };
            if rank(new) > rank(next) {
                next = new;
            }
        };
        while let Some(command) = self.host.next() {
            let answer = commands::run(&mut self.engine, &mut self.clipboard, command.bytes());
            if answer.rc == 0 {
                command.reply(0, answer.result.as_deref());
            } else {
                command.fail(answer.rc, 0);
            }
            want(match answer.action {
                Action::None => Next::Stay,
                Action::Changed => Next::Refresh,
                Action::Show => Next::Show,
                Action::Hide => Next::Hide,
                Action::Quit => Next::Quit,
            });
        }
        let mut hot_key = false;
        while let Some(event) = self.broker.next() {
            match event {
                CxEvent::HotKey(HOT_KEY) => hot_key = true,
                CxEvent::Disable => self.broker.activate(false),
                CxEvent::Enable => self.broker.activate(true),
                CxEvent::Appear | CxEvent::Unique => want(Next::Show),
                CxEvent::Disappear => want(Next::Hide),
                CxEvent::Kill => want(Next::Quit),
                _ => {}
            }
        }
        if hot_key {
            want(self.check_clipboard());
        }
        if let Some(application) = &self.application {
            while let Some((_, event)) = application.next() {
                match event {
                    AppEvent::Quit | AppEvent::ForceQuit => want(Next::Quit),
                    AppEvent::Unhide | AppEvent::ToFront => want(Next::Show),
                    AppEvent::Hide => want(Next::Hide),
                    _ => {}
                }
            }
        }
        next
    }

    fn masks(&self) -> u32 {
        self.host.signal_mask() | self.broker.signal_mask() | self.application.as_ref().map_or(0, Application::signal_mask)
    }

    /// Without a window: until something asks for it, or to quit.
    fn run_hidden(&mut self) -> Next {
        loop {
            let got = Cancel::wait(self.masks());
            if got & Cancel::MASK != 0 {
                return Next::Quit;
            }
            match self.pump() {
                Next::Show => return Next::Show,
                Next::Quit => return Next::Quit,
                _ => {}
            }
        }
    }

    fn rows(&self) -> Vec<String> {
        self.engine.findings().iter().map(|f| gadget_text(&finding_line(&self.engine, f))).collect()
    }

    fn refresh(&self, window: &mut Window<'_>) {
        let rows = self.rows();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let _ = window.set_items(LIST, &rows);
        let _ = window.set_title(&gadget_text(&format!("Harper: {}", self.summary())));
    }

    /// With the window open: until it is closed or hidden, or to quit.
    fn run_shown(&mut self) -> Result<Next, AmigaError> {
        let screen = PubScreen::default_screen()?;
        let rows = self.rows();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let root = Layout::vertical()
            .child(Gadget::list(LIST, &rows).min_size(560, 160))
            .child(
                Layout::horizontal()
                    .child(Gadget::button(CHECK_CLIPBOARD, "Check clipboard"))
                    .child(Gadget::button(APPLY, "Apply suggestion"))
                    .child(Gadget::button(ADD_WORD, "Add word"))
                    .child(Gadget::button(COPY_TEXT, "Copy text"))
                    .child(Gadget::button(HIDE, "Hide")),
            );
        let title = gadget_text(&format!("Harper: {}", self.summary()));
        let spec = WindowSpec { title: &title, drops: true, screen_title: Some("Harper: drop a text file on the window, or copy text and press the hot key"), ..Default::default() };
        let mut window = Window::open(&screen, &spec, root)?;
        loop {
            let got = Cancel::wait(self.masks() | window.signal_mask());
            if got & Cancel::MASK != 0 {
                return Ok(Next::Quit);
            }
            let mut refresh = false;
            match self.pump() {
                Next::Quit => return Ok(Next::Quit),
                Next::Hide => return Ok(Next::Hide),
                Next::Show => {
                    refresh = true;
                    window.to_front();
                }
                Next::Refresh => refresh = true,
                Next::Stay => {}
            }
            while let Some(event) = window.next() {
                // The list's selected row, as a finding's number.
                let selected = window.selected(LIST).ok().flatten().map(|row| row as usize + 1);
                match event {
                    WinEvent::Close | WinEvent::Gadget { id: HIDE, .. } => return Ok(Next::Hide),
                    WinEvent::Gadget { id: CHECK_CLIPBOARD, .. } => {
                        window.set_busy(true);
                        self.check_clipboard();
                        window.set_busy(false);
                        refresh = true;
                    }
                    WinEvent::Gadget { id: APPLY, .. } => {
                        if let Some(n) = selected {
                            refresh |= self.engine.apply(n, 1).is_ok();
                        }
                    }
                    WinEvent::Gadget { id: ADD_WORD, .. } => {
                        if let Some(Ok(finding)) = selected.map(|n| self.engine.finding(n)) {
                            let word = self.engine.matched(finding);
                            window.set_busy(true);
                            refresh |= self.engine.add_word(&word).is_ok();
                            window.set_busy(false);
                        }
                    }
                    WinEvent::Gadget { id: COPY_TEXT, .. } => {
                        if !self.clipboard.write(&amiga_bytes(&self.engine.text())) {
                            self.notify("The text could not be put on the clipboard");
                        }
                    }
                    WinEvent::Dropped => {
                        if let Some(path) = window.dropped().into_iter().next() {
                            window.set_busy(true);
                            if commands::check_file(&mut self.engine, &path).is_none() {
                                self.notify(&format!("{path} could not be read"));
                            }
                            window.set_busy(false);
                            refresh = true;
                        }
                    }
                    _ => {}
                }
            }
            if refresh {
                self.refresh(&mut window);
            }
        }
    }
}

/// Run until asked to quit. The return code for the Shell.
pub fn resident(options: &Options) -> i32 {
    let say = |text: &str| {
        if !options.quiet {
            println!("Harper: {text}");
        }
    };
    if let Err(error) = Cancel::install_handler() {
        say(&format!("Ctrl-C will end the program at once ({error})"));
    }
    // The commodity first: it refuses a second Harper before the engine
    // is loaded, and tells the first one, which shows its window.
    let spec = BrokerSpec { name: "Harper", title: "Harper grammar checker", description: "Checks the text on the clipboard", show_hide: true, priority: options.priority, ..Default::default() };
    let broker = match Broker::new(&spec) {
        Ok(broker) => broker,
        Err(AmigaError::Exists) => {
            say("already running");
            return 5;
        }
        Err(error) => {
            say(&format!("no commodity: {error}"));
            return 20;
        }
    };
    let host = match Host::open(&options.port) {
        Ok(host) => host,
        Err(error) => {
            say(&format!("no ARexx port {}: {error}", options.port));
            return 20;
        }
    };
    let hot_key_set = broker.hot_key(&options.pop_key, HOT_KEY);
    if hot_key_set.is_err() {
        say(&format!("\"{}\" is not a hot key", options.pop_key));
    }
    // Without application.library there are no pop-up messages.
    let application = Application::register("Harper", &RegisterOptions { url_identifier: Some("harper.amigaos4"), no_icon: true, description: Some("Grammar checker"), ..Default::default() }).ok();

    say("loading the dictionary");
    let engine = Engine::new(options.dialect, options.user_dict.clone());
    let mut resident = Resident { engine, clipboard: SystemClipboard, host, broker, application, quiet: options.quiet };
    resident.broker.activate(true);
    let ready = if hot_key_set.is_ok() { format!("ready: ARexx port {}, hot key {}", options.port, options.pop_key) } else { format!("ready: ARexx port {}", options.port) };
    resident.say(&ready);
    resident.notify(&ready);

    let mut next = if options.pop_up { Next::Show } else { Next::Hide };
    loop {
        next = match next {
            Next::Quit => break,
            Next::Show => match resident.run_shown() {
                Ok(next) => next,
                Err(error) => {
                    resident.say(&format!("no window: {error}"));
                    Next::Hide
                }
            },
            _ => resident.run_hidden(),
        };
    }
    resident.say("closing");
    0
}
