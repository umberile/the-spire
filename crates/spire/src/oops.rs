//! When something goes wrong: a log to look at, and a message a person can read.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Log {
    file: Mutex<Option<std::fs::File>>,
    start: Instant,
}
static LOG: OnceLock<Log> = OnceLock::new();
static PATH: OnceLock<PathBuf> = OnceLock::new();

impl log::Log for Log {
    fn enabled(&self, m: &log::Metadata) -> bool {
        // The graphics libraries talk a great deal; keep what matters.
        m.level() <= if m.target().starts_with("spire") { log::Level::Info } else { log::Level::Warn }
    }
    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        let line = format!("{:9.3} {:5} {}: {}\n", self.start.elapsed().as_secs_f32(), r.level(), r.target(), r.args());
        eprint!("{line}");
        if let Some(f) = self.file.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    }
    fn flush(&self) {}
}

/// Start the log. The one from last time is kept beside it.
pub fn start(dir: Option<&std::path::Path>) {
    let file = dir.and_then(|d| {
        let p = d.join("logs").join("spire.log");
        let _ = std::fs::rename(&p, p.with_file_name("spire-last-time.log"));
        let f = std::fs::File::create(&p).ok();
        let _ = PATH.set(p);
        f
    });
    let l = LOG.get_or_init(|| Log { file: Mutex::new(file), start: Instant::now() });
    if log::set_logger(l).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    std::panic::set_hook(Box::new(|i| {
        let what = i.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| i.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        let at = i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        log::error!("stopped unexpectedly at {at}: {what}\n{}", std::backtrace::Backtrace::force_capture());
        if std::thread::current().name() == Some("main") {
            tell("The Spire has stopped", &format!("Something went wrong and the game cannot carry on. Your last save is safe.\n\n{what}\n({at})"));
        }
    }));
}

/// The end of the log, with the player's own folders left out of it.
pub fn tail(n: usize, dir: &std::path::Path) -> String {
    let text = PATH.get().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let mut t = lines[lines.len().saturating_sub(n)..].join("\n").replace(&*dir.to_string_lossy(), "<saves>");
    for k in ["USERPROFILE", "HOME"] {
        if let Ok(h) = std::env::var(k) {
            if h.len() > 3 {
                t = t.replace(&h, "<home>");
            }
        }
    }
    t
}

/// Say it in a window if there can be one, and in the log regardless.
pub fn tell(title: &str, text: &str) {
    log::error!("{title}: {text}");
    let note = PATH.get().map_or(String::new(), |p| format!("\n\nThere is a log at\n{}", p.display()));
    message_box(title, &format!("{text}{note}"));
}

#[cfg(windows)]
mod win {
    #[link(name = "user32")]
    extern "system" {
        pub fn MessageBoxW(w: *mut core::ffi::c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
        pub fn OpenClipboard(w: *mut core::ffi::c_void) -> i32;
        pub fn EmptyClipboard() -> i32;
        pub fn SetClipboardData(format: u32, mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        pub fn CloseClipboard() -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        pub fn AttachConsole(pid: u32) -> i32;
        pub fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
        pub fn GlobalLock(mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        pub fn GlobalUnlock(mem: *mut core::ffi::c_void) -> i32;
    }
    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
}

#[cfg(windows)]
fn message_box(title: &str, text: &str) {
    if std::env::var_os("SPIRE_NO_BOX").is_some() {
        return;
    }
    let (t, x) = (win::wide(title), win::wide(text));
    // SAFETY: both strings end in a zero and outlive the call.
    unsafe { win::MessageBoxW(std::ptr::null_mut(), x.as_ptr(), t.as_ptr(), 0x10 | 0x10000) };
}
#[cfg(not(windows))]
fn message_box(title: &str, text: &str) {
    eprintln!("\n{title}\n\n{text}\n");
}

/// Print to the terminal the game was started from, if there was one.
pub fn use_console() {
    #[cfg(windows)]
    // SAFETY: takes no pointers; failing is harmless.
    unsafe {
        win::AttachConsole(u32::MAX);
    }
}

/// Put words where the next paste will find them. False if that can't be done.
pub fn to_clipboard(s: &str) -> bool {
    #[cfg(windows)]
    // SAFETY: the memory is allocated here, filled within its size, and
    // handed to the system, which owns it from then on.
    unsafe {
        let w = win::wide(&s.replace('\n', "\r\n"));
        if win::OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        win::EmptyClipboard();
        let m = win::GlobalAlloc(2, w.len() * 2);
        let p = win::GlobalLock(m) as *mut u16;
        let mut ok = false;
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len());
            win::GlobalUnlock(m);
            ok = !win::SetClipboardData(13, m).is_null();
        }
        win::CloseClipboard();
        ok
    }
    #[cfg(not(windows))]
    {
        let _ = s;
        false
    }
}
