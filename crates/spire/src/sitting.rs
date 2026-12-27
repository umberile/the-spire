//! How smoothly one sitting ran, place by place, in a file beside the program
//! for the player to send back.
//!
//! It is written again every few seconds while the game runs, so that a crash
//! still leaves one, and by a thread of its own, so that a slow disk is not
//! itself a stutter. It holds the graphics card, the settings and the numbers,
//! and nothing about whose computer it is. Nothing is sent anywhere.

use spire_render::Stats;
use std::collections::VecDeque;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Sixty a second, with a little to spare for clocks that disagree.
const SMOOTH: f32 = 17.5;
const EVERY: Duration = Duration::from_secs(15);
/// Frames are counted by length in steps of a hundredth part, from a tenth of a
/// millisecond to more than ten seconds.
const BINS: usize = 1200;
fn bin(ms: f32) -> usize {
    (((ms * 10.0).max(1.0).ln() * 100.0) as usize).min(BINS - 1)
}
/// Seconds of play to a line in the list of how it went.
const SPAN: f32 = 30.0;
const MOST: usize = 25;
/// Milliseconds. Longer than this is a freeze, or a computer that was put to
/// sleep. It is told, but it would drown everything else in the averages.
const FROZEN: f32 = 10_000.0;

/// One picture: how long since the one before, and where that time went.
pub struct Frame<'a> {
    /// The renderer's number for the picture these times are about.
    pub number: u64,
    pub ms: f32,
    pub sim_ms: f32,
    pub draw_ms: f32,
    pub stats: &'a Stats,
    /// Nothing while a menu is open.
    pub place: Option<&'static str>,
}

/// A run of frames, added up.
#[derive(Clone, Default)]
struct Sum {
    n: u32,
    ms: f32,
    worst: f32,
    gpu: [f32; 3],
    gpu_n: u32,
}

impl Sum {
    fn add(&mut self, f: &Frame) {
        self.n += 1;
        self.ms += f.ms;
        self.worst = self.worst.max(f.ms);
    }
    fn card_said(&mut self, g: [f32; 3]) {
        self.gpu_n += 1;
        for (a, b) in self.gpu.iter_mut().zip(g) {
            *a += b;
        }
    }
    fn mean(&self) -> f32 {
        self.ms / self.n.max(1) as f32
    }
    fn card(&self) -> Option<[f32; 3]> {
        (self.gpu_n > 0).then(|| self.gpu.map(|g| g / self.gpu_n as f32))
    }
    /// What this would cost if nothing made it wait for the screen.
    fn load(&self) -> f32 {
        self.mean().max(self.card().map_or(0.0, |g| g.iter().sum()))
    }
}

struct Place {
    name: &'static str,
    all: Sum,
    bins: Vec<u32>,
    late: u32,
    stutters: u32,
    sim: f32,
    draw: f32,
    tris: u64,
    vram: f32,
    /// The heaviest second here, and where the player stood.
    heavy: Option<(f32, String)>,
}

impl Place {
    fn new(name: &'static str) -> Place {
        Place { name, all: Sum::default(), bins: vec![0; BINS], late: 0, stutters: 0, sim: 0.0, draw: 0.0, tris: 0, vram: 0.0, heavy: None }
    }
    fn at(&self, part: f32) -> f32 {
        let want = ((self.all.n as f32 * part) as u32).min(self.all.n.saturating_sub(1));
        let mut seen = 0;
        for (i, b) in self.bins.iter().enumerate() {
            seen += b;
            if seen > want {
                return (((i as f32 + 0.5) / 100.0).exp() * 0.1).min(self.all.worst);
            }
        }
        0.0
    }
}

struct Stutter {
    number: u64,
    at: f32,
    ms: f32,
    sim: f32,
    draw: f32,
    card: Option<f32>,
    after: String,
    here: String,
}

pub struct Sitting {
    pub path: PathBuf,
    /// The card, the screen and so on, as they stand.
    pub about: String,
    head: String,
    began: Instant,
    wrote: Instant,
    pen: Option<JoinHandle<()>>,
    places: Vec<Place>,
    stutters: Vec<Stutter>,
    notes: Vec<(f32, String)>,
    /// What has happened since the last frame, in case it was slow.
    fresh: Vec<String>,
    last: Option<&'static str>,
    /// How long a frame has been taking lately.
    usual: f32,
    second: Sum,
    span: Sum,
    lines: Vec<String>,
    /// How many freezes, and how long in all.
    frozen: (u32, f32),
    /// The last few frames, and where they were, unless frozen: the card's own times come back late.
    lately: VecDeque<(u64, Option<usize>)>,
}

/// How many frames late that can be, with room to spare.
const LATELY: usize = 16;

fn clock(s: f32) -> String {
    let s = s as u32;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

fn card(g: Option<[f32; 3]>) -> String {
    g.map_or("   -".into(), |g| format!("{:4.1}", g.iter().sum::<f32>()))
}

impl Sitting {
    /// Begin one beside the program or, if nothing may be written there, in
    /// the folder where the saves are.
    pub fn begin(beside: Option<&Path>, saves: &Path) -> Option<Sitting> {
        let [y, mo, d, h, m, s] = now();
        let name = format!("performance {y}-{mo:02}-{d:02} {h:02}-{m:02}-{s:02}.txt");
        let head = format!("The Spire {}, {}{}\nBegan {y}-{mo:02}-{d:02} {h:02}:{m:02}{}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS, if cfg!(debug_assertions) { " (debug)" } else { "" }, if cfg!(windows) { "" } else { " UTC" });
        for dir in beside.into_iter().chain([saves]) {
            let path = dir.join(&name);
            match File::create_new(&path).and_then(|mut f| f.write_all(head.as_bytes())) {
                Ok(()) => {
                    let t = Instant::now();
                    return Some(Sitting {
                        path,
                        about: String::new(),
                        head,
                        began: t,
                        wrote: t,
                        pen: None,
                        places: vec![],
                        stutters: vec![],
                        notes: vec![],
                        fresh: vec![],
                        last: None,
                        usual: 0.0,
                        second: Sum::default(),
                        span: Sum::default(),
                        lines: vec![],
                        frozen: (0, 0.0), lately: VecDeque::new(),
                    });
                }
                Err(e) => log::info!("no performance log in {}: {e}", dir.display()),
            }
        }
        None
    }

    fn time(&self) -> f32 {
        self.began.elapsed().as_secs_f32()
    }

    /// Something that may explain the next slow frame.
    pub fn just(&mut self, what: &str) {
        if self.fresh.len() < 8 {
            self.fresh.push(what.into());
        }
    }

    /// Something worth a line of its own, with the time.
    pub fn note(&mut self, what: String) {
        self.just("a change of settings");
        if self.notes.len() < 200 {
            self.notes.push((self.time(), what));
        }
    }

    pub fn frame(&mut self, f: Frame, here: impl Fn() -> String) {
        self.count(&f, here);
        for (about, ms) in f.stats.answers.into_iter().flatten() {
            self.card_said(about, ms);
        }
    }

    /// Put a time from the card down to the frame it is about, once.
    fn card_said(&mut self, about: u64, ms: [f32; 3]) {
        let Some(k) = self.lately.iter().position(|l| l.0 == about) else { return };
        let Some((_, place)) = self.lately.remove(k) else { return };
        if let Some(s) = self.stutters.iter_mut().rfind(|s| s.number == about) {
            s.card = Some(ms.iter().sum());
        }
        let Some(i) = place else { return };
        self.places[i].all.card_said(ms);
        self.span.card_said(ms);
        if self.last == Some(self.places[i].name) {
            self.second.card_said(ms);
        }
    }

    fn count(&mut self, f: &Frame, here: impl Fn() -> String) {
        let at = self.time();
        let name = f.place.unwrap_or("menus");
        let arrived = self.last != Some(name);
        if arrived {
            self.fresh.push(format!("coming to {name}"));
            self.last = Some(name);
            self.second = Sum::default();
        }
        let i = self.places.iter().position(|p| p.name == name).unwrap_or_else(|| {
            self.places.push(Place::new(name));
            self.places.len() - 1
        });
        if self.lately.len() >= LATELY {
            self.lately.pop_front();
        }
        self.lately.push_back((f.number, (f.ms < FROZEN).then_some(i)));
        if f.ms >= FROZEN {
            self.frozen.0 += 1;
            self.frozen.1 += f.ms / 1000.0;
            self.keep(at, f, &here);
            return;
        }
        let p = &mut self.places[i];
        p.all.add(f);
        p.bins[bin(f.ms)] += 1;
        p.late += (f.ms > SMOOTH) as u32;
        p.sim += f.sim_ms;
        p.draw += f.draw_ms;
        p.tris = p.tris.max(f.stats.tris + f.stats.shadow_tris);
        p.vram = p.vram.max(f.stats.vram_mb);

        // A stutter stands out from the frames around it.
        if f.ms > 25.0 && self.usual > 0.0 && f.ms > self.usual * 2.0 {
            p.stutters += 1;
            self.keep(at, f, &here);
        }
        self.fresh.clear();
        // The first frame somewhere new is held against the old place, and the rest are not.
        self.usual = if arrived {
            0.0
        } else if self.usual == 0.0 {
            f.ms
        } else {
            self.usual + (f.ms.min(self.usual * 3.0) - self.usual) * 0.05
        };

        self.second.add(f);
        if self.second.ms >= 1000.0 {
            let s = std::mem::take(&mut self.second);
            let load = s.load();
            let p = &mut self.places[i];
            if p.heavy.as_ref().is_none_or(|h| load > h.0) {
                p.heavy = Some((load, here()));
            }
        }
        self.span.add(f);
        if self.span.ms >= SPAN * 1000.0 {
            self.line(at);
        }
    }

    /// Put a stutter on the list, if it is among the worst.
    fn keep(&mut self, at: f32, f: &Frame, here: &impl Fn() -> String) {
        if self.stutters.len() >= MOST {
            let least = (0..MOST).min_by(|a, b| self.stutters[*a].ms.total_cmp(&self.stutters[*b].ms)).unwrap_or(0);
            if self.stutters[least].ms >= f.ms {
                return;
            }
            self.stutters.remove(least);
        }
        let after = std::mem::take(&mut self.fresh).join(", ");
        self.stutters.push(Stutter { number: f.number, at, ms: f.ms, sim: f.sim_ms, draw: f.draw_ms, card: None, after, here: here() });
    }

    fn line(&mut self, at: f32) {
        let s = std::mem::take(&mut self.span);
        if s.n > 0 {
            self.lines.push(format!("{:>8}  {:>5.0}  {:>7.1}  {:>7.1}  {:>6}  {}", clock(at), 1000.0 / s.mean(), s.mean(), s.worst, card(s.card()), self.last.unwrap_or("")));
        }
    }

    fn text(&self, end: &str) -> String {
        let mut t = format!("{}{}\n{}\n{end} after {}.\n", self.head, power(), self.about.trim_end(), clock(self.time()));
        let play: Vec<&Place> = self.places.iter().filter(|p| p.name != "menus").collect();
        let n: u32 = play.iter().map(|p| p.all.n).sum();
        if n > 0 {
            let ms: f32 = play.iter().map(|p| p.all.ms).sum();
            let late: u32 = play.iter().map(|p| p.late).sum();
            let st: u32 = play.iter().map(|p| p.stutters).sum();
            t += &format!("\nIn play for {}: {:.0} frames a second on average, {:.1}% of frames too slow for 60 a second, {st} stutters.\n", clock(ms / 1000.0), 1000.0 * n as f32 / ms, 100.0 * late as f32 / n as f32);
        }
        if self.frozen.0 > 0 {
            t += &format!("\nFROZE {} TIMES for over {:.0} seconds, {:.0} seconds in all (or the computer slept). Listed under the worst stutters, and left out of everything else.\n", self.frozen.0, FROZEN / 1000.0, self.frozen.1);
        }
        t += "\nPLACE BY PLACE (milliseconds; 16.7 is 60 a second)\n";
        t += "                                                                          |  processor (ms) |        card (ms)         |  most at once\n";
        t += "place             time   fps    mean  middle 1 in 100    worst  slow% stut. |   world    draw | shadow   world  finish | M tris      MB\n";
        for p in &self.places {
            let k = p.all.n.max(1) as f32;
            let g = p.all.card().map_or("     -       -       -".into(), |g| format!("{:>6.1} {:>7.1} {:>7.1}", g[0], g[1], g[2]));
            t += &format!(
                "{:<12} {:>9} {:>5.0} {:>7.1} {:>7.1} {:>8.1} {:>8.1} {:>6.1} {:>5} | {:>7.1} {:>7.1} | {g} | {:>6.2} {:>7.0}\n",
                p.name,
                clock(p.all.ms / 1000.0),
                1000.0 / p.all.mean(),
                p.all.mean(),
                p.at(0.5),
                p.at(0.99),
                p.all.worst,
                100.0 * p.late as f32 / k,
                p.stutters,
                p.sim / k,
                p.draw / k,
                p.tris as f32 / 1e6,
                p.vram
            );
        }
        t += "\nHEAVIEST SECOND IN EACH PLACE\n";
        for p in &self.places {
            if let Some((ms, here)) = &p.heavy {
                t += &format!("{:<12} {ms:>7.1} ms  {here}\n", p.name);
            }
        }
        t += &format!("\nWORST STUTTERS (at most {MOST})\n");
        let mut v: Vec<&Stutter> = self.stutters.iter().collect();
        v.sort_by(|a, b| b.ms.total_cmp(&a.ms));
        for s in v {
            let after = if s.after.is_empty() { String::new() } else { format!("  after {}", s.after) };
            t += &format!("{:>8}  {:>7.1} ms  (world {:.1}, drawing {:.1}, card {})  {}{after}\n", clock(s.at), s.ms, s.sim, s.draw, s.card.map_or("-".into(), |c| format!("{c:.1}")), s.here);
        }
        t += "\nSETTINGS\n";
        for (at, n) in &self.notes {
            t += &format!("{:>8}  {n}\n", clock(*at));
        }
        t += &format!("\nEVERY {SPAN:.0} SECONDS\n    time    fps     mean    worst    card  place\n");
        for l in &self.lines {
            t += l;
            t.push('\n');
        }
        t
    }

    fn rest(&mut self) {
        if let Some(p) = self.pen.take() {
            let _ = p.join();
        }
    }

    /// Bring the file up to date, if it is time to.
    pub fn tend(&mut self) {
        if self.wrote.elapsed() < EVERY || self.pen.as_ref().is_some_and(|p| !p.is_finished()) {
            return;
        }
        self.rest();
        self.wrote = Instant::now();
        let (path, text) = (self.path.clone(), self.text("Still being played when this was written,"));
        self.pen = Some(std::thread::spawn(move || put(&path, &text)));
    }

    pub fn end(mut self, how: &str) {
        self.rest();
        self.line(self.time());
        put(&self.path, &self.text(how));
    }
}

/// Swapped in whole, so that there is always one that can be read.
fn put(path: &Path, text: &str) {
    let new = path.with_extension("new");
    // Notepad has long wanted both marks at the end of a line.
    let text = if cfg!(windows) { text.replace('\n', "\r\n") } else { text.into() };
    if let Err(e) = std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, path)) {
        log::warn!("performance log: {e}");
    }
}

#[cfg(windows)]
mod win {
    #[repr(C)]
    #[derive(Default)]
    pub struct Time {
        pub year: u16,
        pub month: u16,
        pub weekday: u16,
        pub day: u16,
        pub hour: u16,
        pub minute: u16,
        pub second: u16,
        pub ms: u16,
    }
    #[repr(C)]
    #[derive(Default)]
    pub struct Power {
        pub mains: u8,
        pub flag: u8,
        pub percent: u8,
        pub saver: u8,
        pub left: u32,
        pub full: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetLocalTime(t: *mut Time);
        pub fn GetSystemPowerStatus(p: *mut Power) -> i32;
    }
}

/// A laptop on its battery holds its graphics card back.
fn power() -> String {
    #[cfg(windows)]
    {
        let mut p = win::Power::default();
        // SAFETY: it fills in the one structure it is given.
        if unsafe { win::GetSystemPowerStatus(&mut p) } != 0 {
            let on = match p.mains {
                0 => "battery",
                1 => "mains",
                _ => "not known",
            };
            return format!("Power: {on}{}", if p.saver == 1 { ", battery saver on" } else { "" });
        }
    }
    "Power: not known".into()
}

/// Year, month, day, hour, minute, second: by the wall on Windows, and UTC elsewhere.
fn now() -> [u32; 6] {
    #[cfg(windows)]
    {
        let mut t = win::Time::default();
        // SAFETY: it fills in the one structure it is given.
        unsafe { win::GetLocalTime(&mut t) };
        [t.year, t.month, t.day, t.hour, t.minute, t.second].map(u32::from)
    }
    #[cfg(not(windows))]
    date(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()))
}

/// The date so many seconds after the start of 1970.
#[cfg(any(test, not(windows)))]
fn date(s: u64) -> [u32; 6] {
    let (mut days, s) = ((s / 86400) as u32, (s % 86400) as u32);
    let mut y = 1970;
    let leap = |y: u32| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    while days >= 365 + leap(y) as u32 {
        days -= 365 + leap(y) as u32;
        y += 1;
    }
    let mut m = 0;
    let long = [31, 28 + leap(y) as u32, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    while days >= long[m] {
        days -= long[m];
        m += 1;
    }
    [y, m as u32 + 1, days + 1, s / 3600, s / 60 % 60, s % 60]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("spire-sitting-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn dates_are_right() {
        assert_eq!(date(0), [1970, 1, 1, 0, 0, 0]);
        assert_eq!(date(951_782_400), [2000, 2, 29, 0, 0, 0]);
        assert_eq!(date(1_798_279_402), [2026, 12, 26, 10, 3, 22]);
    }

    #[test]
    fn a_sitting_is_kept_beside_the_program() {
        let (beside, saves) = (folder("beside"), folder("saves"));
        let mut s = Sitting::begin(Some(&beside), &saves).unwrap();
        assert_eq!(s.path.parent(), Some(beside.as_path()));
        s.about = "Card: a test".into();
        s.note("1280 x 720".into());
        let st = Stats { tris: 2_000_000, ..Default::default() };
        let mut go = |ms: f32, place, n: u32| (0..n).for_each(|_| s.frame(Frame { number: 0, ms, sim_ms: 1.0, draw_ms: 2.0, stats: &st, place }, || format!("{place:?} here")));
        go(16.0, None, 50);
        go(10.0, Some("approach"), 990);
        go(200.0, Some("approach"), 1);
        go(10.0, Some("approach"), 109);
        go(40.0, Some("library"), 1000);
        let p = &s.places[1];
        assert_eq!((p.name, p.all.n, p.late, p.stutters), ("approach", 1100, 1, 1));
        assert!((p.at(0.5) - 10.0).abs() < 0.11 && (p.at(0.99) - 10.0).abs() < 0.11 && p.all.worst == 200.0);
        // Slow all through is slow, but only the first of it is a stutter.
        assert_eq!((s.places[2].late, s.places[2].stutters), (1000, 1));
        assert!((s.places[2].at(0.5) - 40.0).abs() < 0.41);
        assert_eq!(s.places[2].heavy.as_ref().unwrap().0, 40.0);
        // However slow, the middle is the middle.
        for i in 0..100 {
            s.frame(Frame { number: 0, ms: 400.0 + i as f32, sim_ms: 1.0, draw_ms: 2.0, stats: &st, place: Some("stars") }, String::new);
        }
        assert!((s.places[3].at(0.5) - 450.0).abs() < 5.0, "{}", s.places[3].at(0.5));
        // A freeze is told, and does not spoil the averages.
        s.just("something large");
        let before = s.places[3].all.ms;
        s.frame(Frame { number: 0, ms: 64_000.0, sim_ms: 1.0, draw_ms: 2.0, stats: &st, place: Some("stars") }, String::new);
        assert_eq!((s.places[3].all.ms, s.frozen), (before, (1, 64.0)));
        // Only the worst are kept, but all of those are.
        for i in 0..60 {
            for ms in [10.0, 10.0, 100.0 + i as f32] {
                s.frame(Frame { number: 0, ms, sim_ms: 1.0, draw_ms: 2.0, stats: &st, place: Some("landing") }, String::new);
            }
        }
        assert_eq!(s.stutters.len(), MOST);
        assert!(s.stutters.iter().any(|x| x.ms == 64_000.0 && x.after == "something large") && s.stutters.iter().all(|x| x.ms > 130.0), "{:?}", s.stutters.iter().map(|x| x.ms).collect::<Vec<_>>());
        let path = s.path.clone();
        s.end("Left cleanly");
        let t = std::fs::read_to_string(&path).unwrap();
        println!("{t}");
        for want in ["Card: a test", "Left cleanly after", "approach", "library", "64000.0 ms", "FROZE 1 TIMES", "1280 x 720"] {
            assert!(t.contains(want), "no \"{want}\" in\n{t}");
        }
        assert_eq!(std::fs::read_dir(&beside).unwrap().count(), 1, "something was left lying about");
    }

    /// The card answers a few frames late, sometimes two at once and sometimes not
    /// at all, and each answer counts once, for the frame it is about.
    #[test]
    fn a_slow_card_is_charged_to_the_right_frame() {
        let beside = folder("card");
        let mut s = Sitting::begin(Some(&beside), &beside).unwrap();
        for n in 1..=200u64 {
            let mut st = Stats::default();
            let card = |n: u64| Some((n, [1.0, if n == 100 { 27.0 } else { 5.0 }, 1.0]));
            match n {
                // The answer to the slow frame keeps everything after it waiting.
                100..=104 => {}
                105 => st.answers = [card(103), card(100), card(102), card(101)],
                // One is never answered, and one is about a picture nobody was shown.
                106 => {}
                107 => st.answers[2] = Some((9_999, [500.0; 3])),
                1 | 2 => {}
                _ => st.answers[0] = card(n - 2),
            }
            let place = if n <= 101 { "atrium" } else { "corridor" };
            s.frame(Frame { number: n, ms: if n == 100 { 30.0 } else { 10.0 }, sim_ms: 1.0, draw_ms: 2.0, stats: &st, place: Some(place) }, String::new);
        }
        let of = |name: &str| s.places.iter().find(|p| p.name == name).map(|p| (p.all.gpu_n, p.all.gpu[1])).unwrap();
        // 1 to 97, and then 100 and 101, which come home from the corridor.
        assert_eq!(of("atrium"), (99, 98.0 * 5.0 + 27.0));
        // 102 and 103, and 106 to 198.
        assert_eq!(of("corridor"), (95, 95.0 * 5.0));
        assert_eq!(s.stutters.iter().map(|x| (x.number, x.card)).collect::<Vec<_>>(), [(100, Some(29.0))]);
        let _ = std::fs::remove_dir_all(&beside);
    }

    #[test]
    fn where_nothing_may_be_written_it_goes_with_the_saves() {
        let saves = folder("fallback");
        let s = Sitting::begin(Some(&saves.join("not there")), &saves).unwrap();
        assert_eq!(s.path.parent(), Some(saves.as_path()));
        assert!(Sitting::begin(None, &saves.join("nor there")).is_none());
    }
}
