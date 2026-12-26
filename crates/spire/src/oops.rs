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
    watch();
}

/// Notice crashes that Rust never sees, such as a graphics driver falling over: say
/// which file they happened in instead of vanishing. Only Windows needs this.
pub fn watch() {
    #[cfg(windows)]
    // SAFETY: the handler is a plain function that lives as long as the program.
    unsafe {
        win::SetUnhandledExceptionFilter(Some(crashed));
        static ONCE: std::sync::Once = std::sync::Once::new();
        if cfg!(debug_assertions) {
            ONCE.call_once(|| {
                win::AddVectoredExceptionHandler(1, overheard);
            });
        }
    }
}

/// DirectX's own checker, when a debugging build turns it on, speaks by raising a harmless
/// exception that carries its text. Put that in the log. The graphics library means to do
/// this as well, but version 31 reads the numbers around the text in place of the text.
#[cfg(windows)]
extern "system" fn overheard(x: *const win::Pointers) -> i32 {
    // SAFETY: Windows hands over a valid record. With this code its first two numbers are how
    // long the text is, counting the zero at its end, and where it is.
    let text = unsafe {
        let r = &*(*x).record;
        if r.code != 0x4001_0006 || r.count < 2 || r.info[1] == 0 {
            return 0;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(r.info[1] as *const u8, r.info[0]))
    };
    let text = text.trim_end_matches(['\0', '\n']);
    if text.starts_with("D3D12 ") || text.starts_with("DXGI ") {
        let bad = text.contains(" ERROR: ") || text.contains(" CORRUPTION: ");
        log::log!(target: "directx", if bad { log::Level::Error } else { log::Level::Debug }, "{text}");
    }
    0 // Not handled: whoever raised it carries on.
}

#[cfg(windows)]
extern "system" fn crashed(x: *const win::Pointers) -> i32 {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ALREADY: AtomicBool = AtomicBool::new(false);
    if ALREADY.swap(true, Ordering::SeqCst) {
        return 0;
    }
    // Straight to the file and the terminal: `eprint!` can be caught by the tests.
    let put = |s: &str| {
        let _ = std::io::stderr().write_all(s.as_bytes());
        if let Some(Ok(mut f)) = LOG.get().map(|l| l.file.try_lock()) {
            if let Some(f) = f.as_mut() {
                let _ = f.write_all(s.as_bytes());
            }
        }
    };
    // SAFETY: Windows hands over a valid record, and `stack` is as long as it is said to be.
    let (code, at, info, stack) = unsafe {
        let r = &*(*x).record;
        let mut stack = [std::ptr::null_mut(); 60];
        let n = win::RtlCaptureStackBackTrace(0, stack.len() as u32, stack.as_mut_ptr(), std::ptr::null_mut());
        (r.code, r.address, r.info[..(r.count as usize).min(2)].to_vec(), stack[..n as usize].to_vec())
    };
    let place = win::whose(at);
    put(&format!("CRASH {code:#x} in {place}, thread {:?}, {info:x?}\n", std::thread::current().name()));
    for a in stack {
        put(&format!("    {}\n", win::whose(a)));
    }
    put(&format!("{}\n", std::backtrace::Backtrace::force_capture()));
    let what = match place.split_once('+') {
        Some((f, _)) if f.ends_with(".dll") => format!("Something crashed in {f}. Your last save is safe.\n\nThat file is not part of the game. If it belongs to your graphics card, installing the newest driver usually puts this right."),
        Some((f, _)) => format!("Something crashed in {f}. Your last save is safe."),
        // An address in no file at all is code that a graphics driver wrote for itself.
        None => "Your graphics driver seems to have crashed. Your last save is safe.\n\nInstalling the newest driver usually puts this right.".into(),
    };
    message_box("The Spire has stopped", &format!("{what}{}", log_note()));
    1 // End here, without the system's own crash report.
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
    message_box(title, &format!("{text}{}", log_note()));
}

fn log_note() -> String {
    PATH.get().map_or(String::new(), |p| format!("\n\nThere is a log at\n{}", p.display()))
}

#[cfg(windows)]
mod win {
    /// What Windows says about a crash. `info` is only filled as far as `count`.
    #[repr(C)]
    pub struct Record {
        pub code: u32,
        pub flags: u32,
        pub next: *const Record,
        pub address: *mut core::ffi::c_void,
        pub count: u32,
        pub info: [usize; 15],
    }
    #[repr(C)]
    pub struct Pointers {
        pub record: *const Record,
        pub context: *const core::ffi::c_void,
    }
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
        pub fn SetUnhandledExceptionFilter(f: Option<extern "system" fn(*const Pointers) -> i32>) -> *mut core::ffi::c_void;
        pub fn AddVectoredExceptionHandler(first: u32, f: extern "system" fn(*const Pointers) -> i32) -> *mut core::ffi::c_void;
        pub fn RtlCaptureStackBackTrace(skip: u32, n: u32, out: *mut *mut core::ffi::c_void, hash: *mut u32) -> u16;
        fn GetModuleHandleExW(flags: u32, at: *const core::ffi::c_void, out: *mut *mut core::ffi::c_void) -> i32;
        fn GetModuleFileNameW(module: *mut core::ffi::c_void, out: *mut u16, n: u32) -> u32;
        #[cfg(test)]
        pub fn RaiseException(code: u32, flags: u32, n: u32, info: *const usize);
        pub fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
        pub fn GlobalLock(mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        pub fn GlobalUnlock(mem: *mut core::ffi::c_void) -> i32;
    }
    /// The program file an address belongs to, and how far into it: `driver.dll+0x1234`.
    pub fn whose(at: *mut core::ffi::c_void) -> String {
        let mut m = std::ptr::null_mut();
        let mut name = [0u16; 512];
        // SAFETY: 6 asks for the module around an address without holding on to it, and
        // the name is given no more room than there is.
        let n = unsafe {
            if GetModuleHandleExW(6, at, &mut m) == 0 {
                return format!("{at:?}");
            }
            GetModuleFileNameW(m, name.as_mut_ptr(), name.len() as u32)
        };
        let path = String::from_utf16_lossy(&name[..n as usize]);
        format!("{}+{:#x}", path.rsplit('\\').next().unwrap_or(""), at as usize - m as usize)
    }
    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
}

#[cfg(windows)]
fn message_box(title: &str, text: &str) {
    // Nobody is there to close a box that a test opens.
    if cfg!(test) || std::env::var_os("SPIRE_NO_BOX").is_some() {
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

#[cfg(all(test, windows))]
mod tests {
    /// Not a test by itself: it takes the whole program down.
    #[test]
    #[ignore]
    fn crash_here() {
        super::watch();
        // SAFETY: crashing is the point.
        unsafe { super::win::RaiseException(0xc0000005, 1, 0, std::ptr::null()) };
    }
    #[test]
    fn a_crash_says_where_it_happened() {
        let me = std::env::current_exe().unwrap();
        let out = std::process::Command::new(&me).args(["oops::tests::crash_here", "--exact", "--ignored"]).env("SPIRE_NO_BOX", "1").output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "it should have crashed");
        assert!(said.contains("CRASH 0xc0000005 in ") && said.contains(".dll+0x"), "it said only: {said}");
        let me = me.file_name().unwrap().to_string_lossy().into_owned();
        assert!(said.contains(&format!("    {me}+0x")), "the game's own part is missing: {said}");
    }
}
