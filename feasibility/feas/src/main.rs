//! Feasibility tests of the AmigaOS features a resident Harper would use.
//!
//!     feas arexx     a public ARexx port HARPER-FEAS: CHECK <text>, QUIT
//!     feas cx        a commodity with the hot key "ctrl alt h"
//!     feas cxkill    tell that commodity to quit
//!     feas clip      write text to the clipboard and read it back
//!     feas args ...  the command line through ReadArgs and through std
//!     feas break     run until Ctrl-C, looking at the task's signal
//!     feas break2    run until Ctrl-C, with a SIGINT handler
//!     feas notify    a Ringhio notification
//!     feas gui       a window with a list; files can be dropped on it
//!     feas vars      a global variable and an icon's tool types
//!
//! Where the `amigaos4` crate has a safe wrapper the test uses it. Where it
//! has none (ARexx, commodities, clipboard, notifications) the test opens
//! the library and uses the raw calls, with the structures written out here:
//! that is the code a wrapper in the crate would hold.

use std::ffi::CStr;
use std::time::Duration;

use amigaos4::port::AmigaMsgPort;
use amigaos4::signal::{self, Cancel};
use amigaos4::sys;
// Not re-exported from `sys` as the other wrappers are.
use amigaos4::sys::wrappers::textclip;

/// Open a library and get one of its interfaces. Never closed: the test ends.
fn open(library: &CStr, version: u32, interface: &CStr, iface_version: u32) -> *mut sys::Interface {
    // SAFETY: both names are NUL-terminated; a NULL tag list is allowed.
    let iface = unsafe {
        let base = sys::exec_open_library(library.as_ptr().cast(), version);
        if base.is_null() {
            core::ptr::null_mut()
        } else {
            sys::exec_get_interface(base, interface.as_ptr().cast(), iface_version, core::ptr::null())
        }
    };
    if iface.is_null() {
        println!("FAILED: {library:?} {version}, interface {interface:?} {iface_version} did not open");
        std::process::exit(20);
    }
    iface
}

/// Set one of the crate's interface globals. `sys` declares them as
/// immutable externs on AmigaOS, although its raw wrappers read them and
/// nothing else sets them in a Rust program: the test writes through a
/// pointer. The symbol is the crate's own weak definition, in `.data`.
fn set_global<T>(global: *const *mut T, interface: *mut sys::Interface) {
    // SAFETY: a writable 4-byte object (see above), set before its first
    // use and by the only task of the test.
    unsafe { global.cast_mut().write(interface.cast()) };
}

// ---- ARexx -------------------------------------------------------------

// struct RexxMsg (rexx/storage.h), the fields a host uses. The offsets are
// asserted against the SDK in feasibility/feas/layout.c.
const RM_ACTION: usize = 28;
const RM_RESULT1: usize = 32;
const RM_RESULT2: usize = 36;
const RM_ARGS: usize = 40;
const RXFF_RESULT: i32 = 1 << 17;

fn arexx() {
    set_global(&raw const sys::IRexxSys, open(c"rexxsyslib.library", 0, c"main", 1));
    let port = AmigaMsgPort::public(b"HARPER-FEAS\0").expect("the port");
    println!("port HARPER-FEAS is open");
    let mut served = 0;
    'serve: loop {
        let got = signal::wait(port.signal_mask() | Cancel::MASK);
        if got & Cancel::MASK != 0 {
            println!("Ctrl-C: closing");
            break;
        }
        while let Some(message) = port.get_raw() {
            // SAFETY: a message at our port; checked to be an ARexx message
            // before its fields are read. ARG0 is an argstring: NUL-ended.
            let (command, wants_result) = unsafe {
                if sys::rexxsys_is_rexx_msg(message.cast()) == 0 {
                    sys::exec_reply_msg(message);
                    continue;
                }
                let base = message as *const u8;
                let action = base.add(RM_ACTION).cast::<i32>().read_unaligned();
                let arg0 = base.add(RM_ARGS).cast::<*const u8>().read_unaligned();
                let length = sys::rexxsys_length_argstring(arg0) as usize;
                let text = core::slice::from_raw_parts(arg0, length);
                (String::from_utf8_lossy(text).into_owned(), action & RXFF_RESULT != 0)
            };
            served += 1;
            println!("command {served}: {command:?} (result wanted: {wants_result})");
            let (verb, rest) = command.split_once(' ').unwrap_or((&command, ""));
            let (rc, result) = match verb.to_ascii_uppercase().as_str() {
                "CHECK" => (0, Some(format!("{} words checked", rest.split_whitespace().count()))),
                "QUIT" => (0, None),
                _ => (10, None),
            };
            // SAFETY: the message is ours until replied. A result string is
            // an argstring the caller frees.
            unsafe {
                let base = message as *mut u8;
                base.add(RM_RESULT1).cast::<i32>().write_unaligned(rc);
                let mut second = 0u32;
                if let (true, Some(text)) = (wants_result && rc == 0, &result) {
                    second = sys::rexxsys_create_argstring(text.as_ptr(), text.len() as u32) as u32;
                }
                base.add(RM_RESULT2).cast::<u32>().write_unaligned(second);
                sys::exec_reply_msg(message);
            }
            if verb.eq_ignore_ascii_case("QUIT") {
                println!("QUIT: closing");
                break 'serve;
            }
        }
    }
    println!("served {served} commands");
}

// ---- Commodities -------------------------------------------------------

/// struct NewBroker (libraries/commodities.h); layout asserted in layout.c.
#[repr(C, packed(2))]
struct NewBroker {
    version: i8,
    name: *const u8,
    title: *const u8,
    descr: *const u8,
    unique: u16,
    flags: u16,
    pri: i8,
    port: *mut sys::MsgPort,
    reserved_channel: i16,
}
const _: () = assert!(core::mem::size_of::<NewBroker>() == 26);

const NB_VERSION: i8 = 5;
const NBU_UNIQUE: u16 = 1;
const CX_FILTER: u32 = 1;
const CX_SEND: u32 = 3;
const CXM_IEVENT: u32 = 1 << 5;
const CXM_COMMAND: u32 = 1 << 6;
const CXCMD_KILL: i32 = 23;
const HOT_KEY_ID: i32 = 77;

fn open_commodities() {
    set_global(&raw const sys::ICommodities, open(c"commodities.library", 37, c"main", 1));
}

fn commodity() {
    open_commodities();
    let port = AmigaMsgPort::new().expect("the port");
    let broker_spec = NewBroker {
        version: NB_VERSION,
        name: c"HarperFeas".as_ptr().cast(),
        title: c"Harper feasibility test".as_ptr().cast(),
        descr: c"Hot key: ctrl alt h".as_ptr().cast(),
        unique: NBU_UNIQUE,
        flags: 0,
        pri: 0,
        port: port.as_ptr(),
        reserved_channel: 0,
    };
    let mut error = 0i32;
    // SAFETY: a filled NewBroker with texts and a port that outlive the
    // broker; the objects are attached as the commodities documentation
    // describes and all deleted with the broker below.
    let broker = unsafe {
        let broker = sys::commodities_cx_broker((&broker_spec as *const NewBroker).cast(), &mut error);
        if broker.is_null() {
            println!("FAILED: CxBroker, error {error}");
            std::process::exit(20);
        }
        let filter = sys::commodities_create_cx_obj(CX_FILTER, c"ctrl alt h".as_ptr() as i32, 0);
        let sender = sys::commodities_create_cx_obj(CX_SEND, port.as_ptr() as i32, HOT_KEY_ID);
        sys::commodities_attach_cx_obj(broker, filter);
        sys::commodities_attach_cx_obj(filter, sender);
        println!("filter error {}", sys::commodities_cx_obj_error(filter.cast_const()));
        sys::commodities_activate_cx_obj(broker, 1);
        broker
    };
    println!("broker HarperFeas is active");
    let mut keys = 0;
    'serve: loop {
        let got = signal::wait(port.signal_mask() | Cancel::MASK);
        if got & Cancel::MASK != 0 {
            println!("Ctrl-C: closing");
            break;
        }
        while let Some(message) = port.get_raw() {
            // SAFETY: a commodities message at our port, replied once read.
            let (kind, id) = unsafe {
                let kind = sys::commodities_cx_msg_type(message as *const _);
                let id = sys::commodities_cx_msg_id(message as *const _);
                sys::exec_reply_msg(message);
                (kind, id)
            };
            if kind == CXM_IEVENT && id == HOT_KEY_ID {
                keys += 1;
                println!("hot key pressed ({keys})");
            } else if kind == CXM_COMMAND {
                println!("command {id}");
                if id == CXCMD_KILL {
                    break 'serve;
                }
            }
        }
    }
    // SAFETY: the broker and what is attached to it; then what is still
    // queued at the port is replied.
    unsafe {
        sys::commodities_delete_cx_obj_all(broker);
        while let Some(message) = port.get_raw() {
            sys::exec_reply_msg(message);
        }
    }
    println!("broker removed after {keys} hot keys");
}

fn commodity_kill() {
    open_commodities();
    // SAFETY: a NUL-terminated name.
    let result = unsafe { sys::commodities_broker_command(c"HarperFeas".as_ptr().cast(), CXCMD_KILL) };
    println!("BrokerCommand(HarperFeas, kill) = {result} (0 = sent)");
}

// ---- Clipboard ---------------------------------------------------------

fn clipboard() {
    set_global(&raw const textclip::ITextClip, open(c"textclip.library", 0, c"main", 1));
    // ISO 8859-1, as AmigaOS programs put text on the clipboard.
    let text: &[u8] = b"This is an test of the caf\xe9 clipboard.";
    // SAFETY: a buffer and its length; the vector read back is the
    // library's and is given back with DisposeClipVector.
    unsafe {
        let written = textclip::textclip_write_clip_vector(text.as_ptr(), text.len() as u32);
        println!("WriteClipVector = {written}");
        let mut vector: sys::STRPTR = core::ptr::null_mut();
        let mut length = 0u32;
        let read = textclip::textclip_read_clip_vector(&mut vector, &mut length);
        println!("ReadClipVector = {read}, {length} bytes");
        if !vector.is_null() {
            let back = core::slice::from_raw_parts(vector, length as usize);
            println!("the same text came back: {}", back == text);
            textclip::textclip_dispose_clip_vector(vector);
        }
    }
}

// ---- Arguments, Ctrl-C, variables ---------------------------------------

fn arguments() {
    println!("std::env::args: {:?}", std::env::args().collect::<Vec<_>>());
    const TEMPLATE: &str = "COMMAND/A,FILES/M,FORMAT/K,DIALECT/K,QUIET/S";
    match amigaos4::dos::args::Args::from_command_line(TEMPLATE) {
        Ok(args) => {
            println!("ReadArgs with {TEMPLATE}:");
            println!("  COMMAND {:?}", args.text("COMMAND"));
            println!("  FILES   {:?}", args.multi("FILES"));
            println!("  FORMAT  {:?}", args.text("FORMAT"));
            println!("  DIALECT {:?}", args.text("DIALECT"));
            println!("  QUIET   {:?}", args.switch("QUIET"));
        }
        Err(error) => println!("ReadArgs failed: {error}"),
    }
}

fn until_break() {
    println!("running until Ctrl-C (60 s at most)");
    for tick in 0..300 {
        if Cancel::requested() {
            println!("Ctrl-C seen at tick {tick}: stopping cleanly");
            std::process::exit(5);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    println!("no Ctrl-C came");
}

/// Ctrl-C through the C library: clib4 turns the break signal into SIGINT
/// before the program can see it, and its default action ends the program.
/// A handler of the program's own lets it stop cleanly instead.
fn until_break_with_handler() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static STOP: AtomicBool = AtomicBool::new(false);
    extern "C" fn on_interrupt(_signal: i32) {
        STOP.store(true, Ordering::Relaxed);
    }
    extern "C" {
        fn signal(number: i32, handler: extern "C" fn(i32)) -> usize;
    }
    const SIGINT: i32 = 2;
    // SAFETY: the C library's signal(); the handler only stores a flag.
    unsafe { signal(SIGINT, on_interrupt) };
    println!("running until Ctrl-C (60 s at most), with a SIGINT handler");
    for tick in 0..300 {
        if STOP.load(Ordering::Relaxed) {
            println!("Ctrl-C seen at tick {tick}: stopping cleanly");
            std::process::exit(5);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    println!("no Ctrl-C came");
}

fn variables() {
    use amigaos4::dos::{get_var, VarScope};
    println!("global variable Language: {:?}", get_var("Language", VarScope::Global));
    println!("tool types of SYS:Utilities/Clock: {:?}", amigaos4::workbench::tool_types("SYS:Utilities/Clock"));
}

// ---- Ringhio ------------------------------------------------------------

fn notify() {
    use amigaos4::application::{Application, RegisterOptions};
    const APPNOTIFY_TITLE: u32 = sys::TAG_USER + 1;
    const APPNOTIFY_TEXT: u32 = sys::TAG_USER + 8;
    let options = RegisterOptions { url_identifier: Some("feasibility.harper"), no_icon: true, ..Default::default() };
    let application = Application::register("HarperFeas", &options).expect("registering");
    set_global(&raw const sys::IApplication, open(c"application.library", 53, c"application", 2));
    let mut tags = [
        sys::TagItem { ti_Tag: APPNOTIFY_TITLE, ti_Data: c"Harper".as_ptr() as u32 },
        sys::TagItem { ti_Tag: APPNOTIFY_TEXT, ti_Data: c"Work:Docs checked: 12 findings".as_ptr() as u32 },
        sys::TagItem { ti_Tag: sys::TAG_DONE, ti_Data: 0 },
    ];
    // SAFETY: a TAG_DONE-ended list of NUL-terminated texts.
    let result = unsafe { sys::application_notify_a(application.id().0, tags.as_mut_ptr()) };
    println!("NotifyA = {result} (0 = queued)");
    std::thread::sleep(Duration::from_secs(8));
}

// ---- Window -------------------------------------------------------------

fn gui() -> amigaos4::error::Result<()> {
    use amigaos4::intuition::PubScreen;
    use amigaos4::reaction::{Event, Gadget, Layout, Window, WindowSpec};
    let screen = PubScreen::default_screen()?;
    let findings = ["3:9  an test -> a test", "5:1  becuase -> because", "7:14 grammer -> grammar"];
    let root = Layout::vertical()
        .child(Gadget::list(1, &findings).label("Findings"))
        .child(Gadget::button(2, "Close"));
    let spec = WindowSpec { title: "Harper feasibility", drops: true, inner_size: Some((420, 200)), ..Default::default() };
    let window = Window::open(&screen, &spec, root)?;
    println!("window open");
    loop {
        let got = signal::wait(window.signal_mask() | Cancel::MASK);
        if got & Cancel::MASK != 0 {
            println!("Ctrl-C: closing");
            return Ok(());
        }
        while let Some(event) = window.next() {
            match event {
                Event::Close => {
                    println!("close gadget");
                    return Ok(());
                }
                Event::Gadget { id: 1, code } => println!("row {code} chosen: {}", findings[code as usize % 3]),
                Event::Gadget { id: 2, .. } => {
                    println!("Close button");
                    return Ok(());
                }
                Event::Dropped => println!("dropped: {:?}", window.dropped()),
                _ => {}
            }
        }
    }
}

fn main() {
    let test = std::env::args().nth(1).unwrap_or_default();
    match test.as_str() {
        "arexx" => arexx(),
        "cx" => commodity(),
        "cxkill" => commodity_kill(),
        "clip" => clipboard(),
        "args" => arguments(),
        "break" => until_break(),
        "break2" => until_break_with_handler(),
        "vars" => variables(),
        "notify" => notify(),
        "gui" => {
            if let Err(error) = gui() {
                println!("FAILED: {error}");
                std::process::exit(20);
            }
        }
        _ => {
            println!("usage: feas arexx|cx|cxkill|clip|args|break|vars|notify|gui");
            std::process::exit(10);
        }
    }
}
