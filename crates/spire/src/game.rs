//! The game as a player meets it: pages, keys, saving, and the world behind
//! them. It knows nothing about windows, so tests can press its keys.

use crate::sound;
use crate::store::{Display, Found, Settings, Store, PALEST};
use glam::{Vec2, Vec3};
use spire_audio::{At, Cue, Msg};
use spire_render::scene::{Camera, Frame};
use spire_render::Stats;
use spire_sim::level::{Art, Iso};
use spire_sim::player::Input;
use spire_sim::sim::{Event, Saved, Sim, DT};
use spire_sim::world::World;
use spire_sim::{places, words};
use std::collections::{HashSet, VecDeque};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
pub use winit::keyboard::KeyCode as K;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Btn {
    Key(K),
    /// 0 left, 1 right, 2 middle.
    Mouse(u8),
}

/// What choosing a line of a menu does.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    None,
    Continue,
    /// Begin, but ask first if that would replace a save.
    Begin,
    BeginAnyway,
    /// Somewhere that is not in the tower, with a save of its own ...
    Aside(&'static str),
    /// ... from its beginning, or from there.
    AsideFresh(&'static str),
    AsideOn(&'static str),
    Settings,
    Controls,
    Journal,
    Open(&'static str),
    Save,
    /// Back to the last save, but ask first if there is something to lose.
    LoadLast,
    LoadLastAnyway,
    /// Use the copy from the save before, of the world named.
    Older(&'static str),
    ToTitle,
    Quit,
    Back,
    Stay,
    Change(usize),
}

#[derive(Clone, Debug)]
pub enum Page {
    Title,
    Loading,
    Pause,
    Settings,
    Controls,
    Journal,
    Reader { doc: &'static str, leaf: usize },
    Ask { title: String, text: String, rows: Vec<(String, Act)> },
    End,
}

/// Something only the window can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Want {
    Quit,
    Display,
    Quality,
    Vsync,
    Picture,
    Report,
}

enum Start {
    New,
    Load(Box<Saved>),
}

/// One line of the settings page.
pub struct Setting {
    pub name: &'static str,
    pub value: String,
}

pub struct Line {
    pub text: String,
    pub left: f32,
    pub age: f32,
    /// Spoken long ago, or only thought.
    pub old: bool,
    /// Said because E was pressed. What E does next waits a moment, so that a
    /// second press does not cut it short.
    pub answer: bool,
}

impl Line {
    fn new(text: &str, left: f32) -> Line {
        Line { text: text.into(), left, age: 0.0, old: false, answer: false }
    }
}

/// What a discipline's buttons do.
pub fn how(a: Art) -> &'static [(&'static str, &'static str)] {
    match a {
        Art::Ignis => &[("Left", "loose an ember"), ("Right", "call a light, send it, call it back")],
        Art::Manus => &[("Left", "take hold, and let go"), ("Right", "push"), ("Wheel", "nearer and farther")],
        Art::Vox => &[("Left", "sing"), ("Right", "ask what things answer to")],
        Art::Gravitas => &[("Left", "make the slate you are looking at your floor"), ("Right", "back to the ordinary down")],
    }
}

/// The same as a line at the foot of the screen, and how to change to another
/// once there is another.
fn lesson(a: Art, s: &Sim) -> String {
    let uses: Vec<String> = how(a).iter().map(|(b, what)| if *b == "Wheel" { format!("{b}: {what}") } else { format!("{b} button: {what}") }).collect();
    let keys: Vec<&str> = Art::ALL.into_iter().filter(|a| s.knows(*a)).map(|a| ["1", "2", "3", "4"][a as usize]).collect();
    let mut t = uses.join(".  ");
    if keys.len() > 1 {
        t += &format!("\n{} or Q: change discipline", keys.join(", "));
    }
    t
}

type Loader = (&'static str, Receiver<Arc<World>>);

pub struct Game {
    pub store: Store,
    pub set: Settings,
    pub sim: Option<Sim>,
    pub playing: bool,
    pub pages: Vec<Page>,
    pub sel: usize,
    /// The line that was lit when a question was put.
    asked: usize,
    /// The first line shown of a list too long for the screen, how many are shown,
    /// and whether to move it so that the chosen line can be seen.
    pub top: usize,
    pub shown: usize,
    pub follow: bool,
    /// A spot next to the page where the pointer is on no line of it.
    pub beside: Vec2,
    pub wants: Vec<Want>,
    pub sounds: Vec<Msg>,
    pub lines: VecDeque<Line>,
    pub toasts: Vec<Line>,
    pub card: Option<Line>,
    pub hint: Option<Line>,
    /// The discipline that hint is about, if it is about one.
    reminding: Option<Art>,
    /// The size of text Settings was laid out at when its arrow was last clicked: the
    /// page keeps still under the pointer until the pointer moves.
    pub steady: Option<(f32, Vec2)>,
    pub fade: f32,
    /// How wide the traveller's eyes are open; none until there is something to see.
    eyes: Option<f32>,
    pub overlay: bool,
    pub stats: Stats,
    /// Screens this computer has, for the settings page.
    pub monitors: Vec<String>,
    /// Which of them is the main one.
    pub main: usize,
    /// What the graphics and sound are running on, for the overlay and report.
    pub about: String,
    /// Milliseconds: whole frames lately, and the last frame's parts.
    pub frames: VecDeque<f32>,
    /// A save was written since this was last looked at.
    pub saved: bool,
    pub sim_ms: f32,
    pub draw_ms: f32,
    pub size: (u32, u32),
    /// Where the pointer is, in pixels.
    pub mouse: Vec2,
    /// What can be clicked, as last drawn: left, top, right, bottom, line, side.
    pub hot: Vec<([f32; 4], usize, i32)>,
    pub leaves: usize,
    worlds: Vec<Arc<World>>,
    loaders: Vec<Loader>,
    want: Option<(&'static str, Start)>,
    held: HashSet<Btn>,
    tapped: HashSet<Btn>,
    /// Keys still down from before a page closed; they mean nothing until let go.
    stale: HashSet<Btn>,
    look: Vec2,
    notches: i32,
    /// Seconds since the discipline in hand last changed.
    pub fresh: f32,
    acc: f32,
    bob: f32,
    /// How far the knees have given on landing: a tick ago, now, and how fast.
    dip: [f32; 3],
    /// Seconds since the game last said that it had saved itself.
    since_told: f32,
    clock: f32,
    taught: u32,
    /// Which disciplines have said what their buttons do, this sitting.
    told: [bool; 4],
    /// Keys are where they are on a French keyboard, which prints other letters on some.
    azerty: bool,
    /// How long a mouse button has been held on a page.
    leant: f32,
    /// Field of view of the picture behind the title, in radians.
    view: f32,
    /// The surfaces on the card are the small ones, for a machine set to Low.
    pub coarse: bool,
    from: Vec3,
    been: HashSet<usize>,
    ending: Option<f32>,
    settings_dirty: bool,
}

pub const HOME: &str = "approach";
/// How quickly knees give and straighten, per second.
const KNEES: f32 = 14.0;
const LAB: &str = "lab";
/// The newest floor by itself, for whoever would sooner not climb up to it.
pub const WOOD: &str = "felling";
fn aside(w: &str) -> &'static str {
    if w == WOOD { "The Greenwood" } else { "The test room" }
}
/// 50 degrees up and down.
const TITLE_VIEW: f32 = 0.872_664_6;
const LEAVE: &str = "Leave";

fn ask(title: &str, text: String, rows: &[(&str, Act)]) -> Page {
    Page::Ask { title: title.into(), text, rows: rows.iter().map(|(a, b)| (a.to_string(), b.clone())).collect() }
}

#[cfg(not(test))]
fn build(name: &str) -> Option<Arc<World>> {
    places::by_name(name).map(Arc::new)
}
/// The tower is a gigabyte, and a dozen tests at once would each build their own.
#[cfg(test)]
fn build(name: &str) -> Option<Arc<World>> {
    static BUILT: std::sync::Mutex<Vec<Arc<World>>> = std::sync::Mutex::new(vec![]);
    let mut all = BUILT.lock().unwrap();
    if let Some(w) = all.iter().find(|w| w.name == name) {
        return Some(w.clone());
    }
    all.push(Arc::new(places::by_name(name)?));
    all.last().cloned()
}

fn lettered(s: &str, azerty: bool) -> String {
    const PAIRS: [(&str, &str); 3] = [("W A S D", "Z Q S D"), (" or Q:", " or A:"), ("Q or wheel", "A or wheel")];
    PAIRS.iter().fold(s.to_string(), |s, (us, fr)| if azerty { s.replace(us, fr) } else { s.replace(fr, us) })
}

impl Game {
    pub fn new(store: Store) -> Game {
        let (set, trouble) = match store.settings() {
            Found::Good(s) => (s, None),
            Found::Older(s) => (s, None),
            Found::Nothing => (Settings::default(), None),
            Found::Damaged { why, .. } => {
                log::warn!("settings unreadable: {why}");
                (Settings::default(), Some(ask("Settings", "Your settings file could not be read, so the usual settings are in use. The old file has been kept beside the new one.".into(), &[("Go on", Act::Back)])))
            }
        };
        let mut g = Game {
            store,
            set,
            sim: None,
            playing: false,
            pages: vec![Page::Title],
            sel: 0,
            asked: 0,
            top: 0,
            shown: usize::MAX,
            follow: false,
            beside: Vec2::ZERO,
            wants: vec![],
            sounds: vec![],
            lines: VecDeque::new(),
            toasts: vec![],
            card: None,
            hint: None,
            reminding: None,
            steady: None,
            fade: 1.0,
            eyes: None,
            overlay: false,
            stats: Stats::default(),
            monitors: vec!["Main screen".into()],
            main: 0,
            about: String::new(),
            frames: VecDeque::new(),
            saved: false,
            sim_ms: 0.0,
            draw_ms: 0.0,
            size: (1280, 720),
            mouse: Vec2::splat(-1.0),
            hot: vec![],
            leaves: 1,
            worlds: vec![],
            loaders: vec![],
            want: None,
            held: HashSet::new(),
            tapped: HashSet::new(),
            stale: HashSet::new(),
            look: Vec2::ZERO,
            notches: 0,
            fresh: 9.0,
            acc: 0.0,
            bob: 0.0,
            dip: [0.0; 3],
            since_told: 1e3,
            clock: 0.0,
            taught: 0,
            told: [false; 4],
            azerty: false,
            leant: 0.0,
            view: TITLE_VIEW,
            coarse: false,
            from: Vec3::ZERO,
            been: HashSet::new(),
            ending: None,
            settings_dirty: false,
        };
        g.coarse = g.set.quality == 0;
        g.pages.extend(trouble);
        g.fetch(HOME);
        g
    }

    // ---- Worlds ----

    /// Build a place on another thread, unless it is built or being built.
    fn fetch(&mut self, name: &'static str) {
        if self.worlds.iter().any(|w| w.name == name) || self.loaders.iter().any(|l| l.0 == name) {
            return;
        }
        let (tx, rx) = channel();
        let go = move || {
            let t = std::time::Instant::now();
            if let Some(w) = build(name) {
                log::info!("built {name} in {:.2} s", t.elapsed().as_secs_f32());
                let _ = tx.send(w);
            }
        };
        if let Err(e) = std::thread::Builder::new().name(format!("build {name}")).stack_size(16 << 20).spawn(go) {
            log::error!("no thread to build {name}: {e}");
        }
        self.loaders.push((name, rx));
    }

    fn go(&mut self, name: &'static str, start: Start) {
        self.want = Some((name, start));
        self.pages.push(Page::Loading);
        self.fetch(name);
        self.arrivals();
    }

    fn arrivals(&mut self) {
        let mut i = 0;
        while i < self.loaders.len() {
            match self.loaders[i].1.try_recv() {
                Ok(w) => {
                    self.worlds.push(w);
                    self.loaders.remove(i);
                }
                Err(TryRecvError::Disconnected) => {
                    let (name, _) = self.loaders.remove(i);
                    log::error!("{name} could not be built");
                    self.pages.retain(|p| !matches!(p, Page::Loading));
                    self.want = None;
                    self.open(ask("The Spire", "That place could not be built. The log says why.".into(), &[("Go back", Act::Back)]));
                }
                Err(TryRecvError::Empty) => i += 1,
            }
        }
        if let Some((name, _)) = &self.want {
            if let Some(w) = self.worlds.iter().find(|w| w.name == *name).cloned() {
                let (_, s) = self.want.take().unwrap();
                self.arrive(w, s);
            }
        }
        if self.sim.is_none() {
            if let Some(w) = self.worlds.iter().find(|w| w.name == HOME) {
                self.sim = Some(Sim::new(w.clone()));
                self.fade = 1.0;
            }
        }
    }

    fn arrive(&mut self, w: Arc<World>, start: Start) {
        let fresh = matches!(start, Start::New);
        let sim = match start {
            Start::New => Ok(Sim::new(w)),
            Start::Load(s) => Sim::load(w, &s),
        };
        self.pages.retain(|p| !matches!(p, Page::Loading));
        match sim {
            Ok(s) => {
                self.card = None;
                self.taught = if fresh { 0 } else { 9 };
                self.from = s.player.pos;
                self.been = [s.player.area].into();
                if fresh {
                    self.show_card(s.world.areas[s.player.area].title);
                }
                self.sim = Some(s);
                self.playing = true;
                self.pages.clear();
                self.lines.clear();
                (self.hint, self.reminding) = (None, None);
                self.ending = None;
                self.fade = 1.0;
                (self.acc, self.look, self.bob, self.dip) = (0.0, Vec2::ZERO, 0.0, [0.0; 3]);
                self.settle_keys();
                // Whoever comes back next day has forgotten the buttons.
                if let Some(a) = self.sim.as_ref().and_then(|s| s.chosen).filter(|_| !fresh) {
                    self.remind(a);
                }
            }
            Err(why) => {
                log::error!("save refused: {why}");
                self.open(ask("Continue", format!("The saved game was read, but it does not fit this version of the game: {why}. It has been left where it is."), &[("Go back", Act::Back)]));
            }
        }
    }

    fn show_card(&mut self, s: &str) {
        // Places on the way to somewhere else have no name.
        if !s.is_empty() {
            self.card = Some(Line::new(s, 5.5));
        }
    }

    fn remind(&mut self, a: Art) {
        let Some(s) = &self.sim else { return };
        if !self.told[a as usize] {
            self.hint = Some(Line::new(&self.lettered(&lesson(a, s)), 9.0));
            self.reminding = Some(a);
        } else if self.reminding.take().is_some_and(|b| b != a) {
            // What is up is about the one gone past on the way here.
            self.hint = None;
        }
    }

    fn to_title(&mut self) {
        self.playing = false;
        self.pages = vec![Page::Title];
        self.sel = 0;
        self.lines.clear();
        (self.card, self.hint, self.ending) = (None, None, None);
        self.sim = None;
        self.fade = 1.0;
        self.arrivals();
    }

    // ---- Saving ----

    pub fn save(&mut self, say: bool) -> bool {
        let Some(s) = self.sim.as_ref().filter(|_| self.playing) else { return true };
        match self.store.save(&s.save()) {
            Ok(()) => {
                self.saved = true;
                if say {
                    self.toast("Saved");
                }
                true
            }
            Err(e) => {
                log::error!("saving failed: {e}");
                self.toast("The game could not be saved. The log says why.");
                false
            }
        }
    }

    fn resume_save(&mut self, world: &'static str) {
        match self.store.load(world) {
            Found::Good(s) => self.go(world, Start::Load(Box::new(s))),
            Found::Nothing => self.go(world, Start::New),
            Found::Older(_) => self.open(ask(
                "Continue",
                "Your last save could not be read, and has been put aside. The save before it is in good order.".into(),
                &[("Use the save before it", Act::Older(world)), ("Go back", Act::Back)],
            )),
            Found::Damaged { why, moved, older } => {
                log::error!("damaged save: {why}");
                let kept = match moved.as_ref().and_then(|p| p.file_name()) {
                    Some(n) => format!("It has not been deleted. It is still in the saves folder, now named {}.", n.to_string_lossy()),
                    None => "It has not been touched.".to_string(),
                };
                let text = format!("Your saved game is damaged and could not be read. {kept}");
                let page = if older.is_some() {
                    ask("Continue", format!("{text}\n\nThe save before it is in good order."), &[("Use the save before it", Act::Older(world)), ("Go back", Act::Back)])
                } else {
                    ask("Continue", text, &[("Go back", Act::Back)])
                };
                self.open(page);
            }
        }
    }

    pub fn toast(&mut self, s: &str) {
        self.toasts.retain(|t| t.text != s);
        self.toasts.push(Line::new(s, 3.5));
    }

    fn say(&mut self, s: &str) {
        self.lines.clear();
        self.lines.push_back(Line::new(s, 2.2 + s.len() as f32 * 0.058));
    }

    // ---- Pages ----

    fn open(&mut self, p: Page) {
        let journal = matches!(p, Page::Journal);
        if matches!(p, Page::Ask { .. }) {
            self.asked = self.sel;
        }
        self.pages.push(p);
        self.sel = 0;
        if journal {
            // The newest paper is the one most likely wanted, and it is the last.
            self.sel = self.rows().len().saturating_sub(2);
            (self.top, self.follow) = (0, true);
        }
        self.hot.clear();
    }

    /// Write the settings down if they have changed.
    pub fn keep_settings(&mut self) {
        if std::mem::take(&mut self.settings_dirty) {
            if let Err(e) = self.store.keep_settings(&self.set) {
                log::error!("settings not kept: {e}");
                self.toast("The settings could not be saved. The log says why.");
            }
        }
    }

    fn close(&mut self) {
        self.keep_settings();
        let gone = if self.pages.len() > 1 || self.playing { self.pages.pop() } else { None };
        // Back on the line that opened it.
        let by = match gone {
            Some(Page::Reader { doc, .. }) => Some(Act::Open(doc)),
            Some(Page::Settings) => Some(Act::Settings),
            Some(Page::Controls) => Some(Act::Controls),
            Some(Page::Journal) => Some(Act::Journal),
            _ => None,
        };
        self.sel = by.and_then(|a| self.rows().iter().position(|r| r.1 == a)).unwrap_or(0);
        if matches!(gone, Some(Page::Ask { .. })) {
            self.sel = self.asked.min(self.rows().len().saturating_sub(1));
        }
        self.follow = true;
        self.hot.clear();
        self.settle_keys();
    }

    /// Whatever is pressed right now was meant for the page that just went.
    fn settle_keys(&mut self) {
        self.notches = 0;
        let doing = [Btn::Key(K::KeyE), Btn::Key(K::Space), Btn::Key(K::Enter), Btn::Key(K::KeyF), Btn::Mouse(0), Btn::Mouse(1)];
        self.stale = self.held.iter().copied().filter(|b| doing.contains(b)).collect();
        self.tapped.clear();
        self.look = Vec2::ZERO;
    }

    /// The world moves and the mouse turns the head.
    pub fn in_hand(&self) -> bool {
        self.playing && self.pages.is_empty()
    }

    pub fn rows(&self) -> Vec<(String, Act)> {
        let r = |v: &[(&str, Act)]| v.iter().map(|(a, b)| (a.to_string(), b.clone())).collect();
        match self.pages.last() {
            Some(Page::Title) => {
                let mut v = vec![];
                if self.store.has_save(HOME) {
                    v.push(("Continue".to_string(), Act::Continue));
                }
                v.extend::<Vec<_>>(r(&[("Begin", Act::Begin), ("Settings", Act::Settings), ("Controls", Act::Controls), (aside(WOOD), Act::Aside(WOOD)), (aside(LAB), Act::Aside(LAB)), ("Leave", Act::Quit)]));
                v
            }
            Some(Page::Pause) => r(&[
                ("Go on", Act::Back),
                ("Journal", Act::Journal),
                ("Save", Act::Save),
                ("Return to the last save", Act::LoadLast),
                ("Settings", Act::Settings),
                ("Controls", Act::Controls),
                ("Save and return to the title", Act::ToTitle),
                ("Save and leave", Act::Quit),
            ]),
            Some(Page::Settings) => {
                let mut v: Vec<_> = (0..self.settings().len()).map(|i| (self.settings()[i].name.to_string(), Act::Change(i))).collect();
                v.push(("Done".into(), Act::Back));
                v
            }
            Some(Page::Journal) => {
                let mut v: Vec<_> = self
                    .sim
                    .iter()
                    .flat_map(|s| s.journal.iter())
                    .filter_map(|j| words::doc(j))
                    .map(|d| (d.title.to_string(), Act::Open(d.id)))
                    .collect();
                v.push(("Close the journal".into(), Act::Back));
                v
            }
            Some(Page::Controls) => r(&[("Done", Act::Back)]),
            Some(Page::Ask { rows, .. }) => rows.clone(),
            Some(Page::End) => r(&[("Stay a while longer", Act::Stay), ("Return to the title", Act::ToTitle)]),
            _ => vec![],
        }
    }

    /// The screen to be on: the one chosen, if it is there, or else the main one.
    pub fn screen(&self) -> usize {
        self.set.monitor.filter(|n| *n < self.monitors.len()).unwrap_or(self.main)
    }

    pub fn settings(&self) -> Vec<Setting> {
        let s = &self.set;
        let yes = |b: bool| if b { "On" } else { "Off" }.to_string();
        let pc = |v: f32| format!("{:.0}%", v * 100.0);
        let l = |name, value| Setting { name, value };
        vec![
            l("Display", match s.display { Display::Windowed => "Window", Display::Borderless => "Borderless", Display::Fullscreen => "Fullscreen" }.into()),
            l("Screen", self.monitors.get(self.screen()).cloned().unwrap_or_default()),
            l("Wait for the screen (V-sync)", yes(s.vsync)),
            l("Picture quality", ["Low", "Medium", "High"][s.quality.min(2) as usize].into()),
            l("Field of view", format!("{:.0}°", s.fov)),
            l("Head movement when walking", pc(s.bob)),
            l("Mouse sensitivity", format!("{:.2}", s.mouse)),
            l("Mouse up looks down", yes(s.invert)),
            l("Volume", pc(s.volume)),
            l("Text size", pc(s.text)),
            l("Darkness behind text", pc(s.plates)),
        ]
    }

    /// `d` is -1 or 1. `wrap` is for a plain press on the line itself.
    fn change(&mut self, i: usize, d: i32, wrap: bool) {
        let turn = |v: usize, n: usize| (v as i32 + d).rem_euclid(n.max(1) as i32) as usize;
        let slide = |v: f32, by: f32, lo: f32, hi: f32| {
            let n = ((v + by * d as f32) / by).round() * by;
            if wrap && n > hi + 1e-4 { lo } else { n.clamp(lo, hi) }
        };
        let was = self.set.clone();
        let screen = self.screen();
        let s = &mut self.set;
        match i {
            0 => s.display = [Display::Windowed, Display::Borderless, Display::Fullscreen][turn(s.display as usize, 3)],
            1 if self.monitors.len() > 1 => s.monitor = Some(turn(screen, self.monitors.len())),
            2 => s.vsync = !s.vsync,
            3 => s.quality = turn(s.quality as usize, 3) as u8,
            4 => s.fov = slide(s.fov, 5.0, 65.0, 115.0),
            5 => s.bob = slide(s.bob, 0.1, 0.0, 1.0),
            6 => {
                // Finer where a small change is felt more.
                let v = s.mouse + d as f32 * 0.01;
                s.mouse = slide(s.mouse, if v < 1.0 { 0.05 } else if v < 2.0 { 0.1 } else { 0.25 }, 0.1, 4.0);
            }
            7 => s.invert = !s.invert,
            8 => s.volume = slide(s.volume, 0.05, 0.0, 1.0),
            9 => s.text = slide(s.text, 0.1, 0.8, 1.6),
            10 => s.plates = slide(s.plates, 0.05, PALEST, 1.0),
            _ => return,
        }
        if *s != was {
            self.settings_dirty = true;
        }
        if s.display != Display::Windowed {
            s.full = s.display;
        }
        let (quality, vsync, volume, display) = (s.quality, s.vsync, s.volume, s.display != was.display || s.monitor != was.monitor);
        if display {
            self.wants.push(Want::Display);
        }
        if quality != was.quality {
            self.wants.push(Want::Quality);
            // The surfaces are made ready once, when the game starts.
            let note = ["Textures will be lighter once the game is started again", "Textures will be sharper once the game is started again"];
            self.toasts.retain(|t| !note.contains(&t.text.as_str()));
            if (quality == 0) != self.coarse {
                self.toast(note[self.coarse as usize]);
                self.toasts.last_mut().unwrap().left = 7.0;
            }
        }
        if vsync != was.vsync {
            self.wants.push(Want::Vsync);
        }
        if volume != was.volume {
            // Something to judge it by, as loud as it would be in the world.
            self.sounds.extend(self.air());
            return self.menu_sound(Cue::Put, 1.0);
        }
        self.tick_sound();
    }

    fn tick_sound(&mut self) {
        self.menu_sound(Cue::Tick, 1.0);
    }

    /// The menus are not in the world, and a pause does not turn them down. Books
    /// are in it: where nothing makes a sound, neither do they.
    fn menu_sound(&mut self, c: Cue, gain: f32) {
        let book = c == Cue::Page || matches!(self.pages.first(), Some(Page::Journal | Page::Reader { .. }));
        if !(book && self.playing && self.sim.as_ref().is_some_and(|s| s.hush() > 0.5)) {
            self.sounds.push(Msg::Menu(c, At { gain, ..At::HERE }));
        }
    }

    pub fn act(&mut self, a: Act) {
        match a {
            Act::None => {}
            Act::Continue => self.resume_save(HOME),
            Act::Older(w) => {
                // The damaged file is out of the way; the copy takes its place.
                self.pages.pop();
                match self.store.use_older(w) {
                    Ok(()) => self.resume_save(w),
                    Err(e) => {
                        log::error!("the older save could not be used: {e}");
                        self.toast("That save could not be used either. The log says why.");
                    }
                }
            }
            Act::Begin if self.store.has_save(HOME) => self.open(ask(
                "Begin",
                "You have a saved game. Beginning again will replace it at the first place the game saves.".into(),
                &[("Go back", Act::Back), ("Begin again", Act::BeginAnyway)],
            )),
            Act::Begin | Act::BeginAnyway => self.go(HOME, Start::New),
            Act::Aside(w) if self.store.has_save(w) => self.open(ask(
                aside(w),
                "You have been here before.".into(),
                &[("Carry on from there", Act::AsideOn(w)), ("Start it afresh", Act::AsideFresh(w)), ("Go back", Act::Back)],
            )),
            Act::Aside(w) | Act::AsideFresh(w) => self.go(w, Start::New),
            Act::Settings => self.open(Page::Settings),
            Act::Controls => self.open(Page::Controls),
            Act::Journal => self.open(Page::Journal),
            Act::Open(doc) => {
                self.open(Page::Reader { doc, leaf: 0 });
                self.menu_sound(Cue::Page, 0.8);
            }
            Act::Save => {
                self.save(true);
            }
            Act::LoadLast if self.playing && self.sim.as_ref().is_some_and(|s| self.store.has_save(s.world.name)) => {
                let when = match self.sim.as_ref().and_then(|s| self.store.since_save(s.world.name)) {
                    None => "",
                    Some(0) => "It was made less than a minute ago. ",
                    Some(1) => "It was made a minute ago. ",
                    Some(m) if m < 100 => &format!("It was made {m} minutes ago. "),
                    Some(m) => &format!("It was made about {} hours ago. ", (m + 30) / 60),
                };
                self.open(ask(
                    "Return to the last save",
                    format!("{when}What you have done since then will be lost."),
                    &[("Stay here", Act::Back), ("Return to it", Act::LoadLastAnyway)],
                ));
            }
            Act::LoadLast | Act::LoadLastAnyway | Act::AsideOn(_) => {
                let w = if let Act::AsideOn(w) = a { w } else { self.sim.as_ref().map_or(HOME, |s| s.world.name) };
                if self.store.has_save(w) {
                    self.resume_save(w);
                } else {
                    self.toast("There is no save yet");
                }
            }
            Act::ToTitle => {
                if self.save(false) || !self.playing {
                    self.to_title();
                }
            }
            Act::Quit => {
                if self.save(false) {
                    self.wants.push(Want::Quit);
                } else {
                    self.open(ask(LEAVE, "The game could not be saved. If you leave now you will lose what you have done since the last save.".into(), &[("Go back", Act::Back), ("Leave anyway", Act::None)]));
                }
            }
            Act::Back => self.close(),
            Act::Stay => {
                // What is left of the dark goes by itself.
                self.ending = None;
                self.close();
            }
            Act::Change(i) => self.change(i, 1, true),
        }
    }

    /// The window's own cross, or Alt and F4. It saves and leaves, and says so if it
    /// cannot save. Whoever asks a second time has read that, or cannot see it.
    pub fn close_window(&mut self) {
        if matches!(self.pages.last(), Some(Page::Ask { title, .. }) if title == LEAVE) {
            self.save(false);
            self.wants.push(Want::Quit);
        } else {
            self.act(Act::Quit);
        }
    }

    /// Turn over, or close the last leaf.
    fn turn(&mut self, d: i32) {
        let n = self.leaves;
        if let Some(Page::Reader { leaf, .. }) = self.pages.last_mut() {
            let to = *leaf as i32 + d;
            if to >= n as i32 {
                self.close();
            } else if to >= 0 {
                *leaf = to as usize;
                self.menu_sound(Cue::Page, 0.7);
            }
        }
    }

    // ---- Keys ----

    pub fn press(&mut self, b: Btn, repeat: bool) {
        match b {
            Btn::Key(K::F3) if !repeat => return self.overlay = !self.overlay,
            Btn::Key(K::F4) if !repeat => return self.wants.push(Want::Report),
            Btn::Key(K::F12) if !repeat => return self.wants.push(Want::Picture),
            Btn::Key(K::F11) if !repeat => {
                let s = &mut self.set;
                if s.display == Display::Windowed {
                    s.display = s.full;
                } else {
                    (s.full, s.display) = (s.display, Display::Windowed);
                }
                let _ = self.store.keep_settings(&self.set);
                return self.wants.push(Want::Display);
            }
            _ => {}
        }
        if !repeat {
            self.held.insert(b);
        }
        if self.in_hand() {
            if repeat {
                return;
            }
            match b {
                Btn::Key(K::Escape | K::KeyP) => self.open(Page::Pause),
                Btn::Key(K::KeyJ | K::Tab) => self.open(Page::Journal),
                Btn::Key(K::F5) => {
                    self.save(true);
                }
                _ => {
                    if !self.stale.contains(&b) {
                        self.tapped.insert(b);
                    }
                }
            }
            return;
        }
        if let Some(Page::Reader { .. }) = self.pages.last() {
            match b {
                Btn::Key(K::Escape) if !repeat => self.close(),
                // Two of these also mean walking: not until they are pressed again.
                Btn::Key(K::KeyE | K::Enter | K::Space | K::ArrowRight | K::KeyD | K::PageDown) | Btn::Mouse(0) if !repeat => {
                    self.turn(1);
                    if self.in_hand() {
                        self.stale.insert(b);
                    }
                }
                Btn::Key(K::ArrowLeft | K::KeyA | K::PageUp) | Btn::Mouse(1) if !repeat => self.turn(-1),
                _ => {}
            }
            return;
        }
        let rows = self.rows();
        if rows.is_empty() {
            return;
        }
        self.sel = self.sel.min(rows.len() - 1);
        match b {
            Btn::Key(K::ArrowUp | K::KeyW) => {
                self.sel = (self.sel + rows.len() - 1) % rows.len();
                self.follow = true;
                self.tick_sound();
            }
            Btn::Key(K::ArrowDown | K::KeyS) => {
                self.sel = (self.sel + 1) % rows.len();
                self.follow = true;
                self.tick_sound();
            }
            Btn::Key(K::ArrowLeft | K::KeyA) => {
                if let Act::Change(i) = rows[self.sel].1 {
                    self.change(i, -1, false);
                }
            }
            Btn::Key(K::ArrowRight | K::KeyD) => {
                if let Act::Change(i) = rows[self.sel].1 {
                    self.change(i, 1, false);
                }
            }
            Btn::Key(K::Enter | K::NumpadEnter | K::KeyE | K::Space) if !repeat => self.choose(self.sel, 0),
            Btn::Key(K::Escape) if !repeat => match self.pages.last() {
                Some(Page::Title | Page::Loading | Page::End) => {}
                _ => self.close(),
            },
            Btn::Key(K::KeyJ | K::Tab) if !repeat && matches!(self.pages.last(), Some(Page::Journal)) => self.close(),
            Btn::Key(K::KeyP) if !repeat && matches!(self.pages.last(), Some(Page::Pause)) => self.close(),
            Btn::Mouse(0) => {
                self.leant = 0.0;
                if let Some((i, side)) = self.under() {
                    self.sel = i;
                    let was = self.set.text;
                    self.choose(i, side);
                    self.keep_still(was);
                }
            }
            _ => {}
        }
    }

    fn choose(&mut self, i: usize, side: i32) {
        let Some((_, a)) = self.rows().get(i).cloned() else { return };
        match (a, side) {
            (Act::Change(i), d) if d != 0 => self.change(i, d, false),
            (Act::None, _) => self.wants.push(Want::Quit),
            (a, _) => {
                self.tick_sound();
                self.act(a);
            }
        }
    }

    pub fn release(&mut self, b: Btn) {
        self.held.remove(&b);
        self.stale.remove(&b);
    }

    /// The line under the pointer, and which of its arrows if any. They lie on
    /// top of the line they belong to.
    fn under(&self) -> Option<(usize, i32)> {
        let m = self.mouse;
        self.hot.iter().rev().find(|(r, ..)| m.x >= r[0] && m.x < r[2] && m.y >= r[1] && m.y < r[3]).map(|h| (h.1, h.2))
    }

    /// Move a long list under the pointer. The line that is lit is always the one
    /// a click would open.
    fn scroll(&mut self, by: i32) {
        let n = self.rows().len();
        let to = (self.top as i32 + by).clamp(0, n.saturating_sub(self.shown) as i32) as usize;
        let moved = to as i32 - self.top as i32;
        for h in &mut self.hot {
            h.1 = (h.1 as i32 + moved) as usize;
        }
        self.top = to;
        self.sel = self.under().map_or(self.sel, |h| h.0).clamp(to, to.saturating_add(self.shown).min(n) - 1);
    }

    /// A key typed this letter. Keys are known by where they are, so that walking
    /// falls under the hand on any keyboard, but on a French one the letters printed
    /// there are not the ones in our words.
    pub fn typed(&mut self, k: K, letter: char) {
        let was = self.azerty;
        match (k, letter.to_ascii_uppercase()) {
            (K::KeyW, 'Z') | (K::KeyZ, 'W') | (K::KeyQ, 'A') | (K::KeyA, 'Q') => self.azerty = true,
            (K::KeyW, 'W') | (K::KeyZ, 'Z') | (K::KeyQ, 'Q') | (K::KeyA, 'A') => self.azerty = false,
            _ => {}
        }
        if let Some(h) = self.hint.as_mut().filter(|_| was != self.azerty) {
            h.text = lettered(&lettered(&h.text, false), self.azerty);
        }
    }
    /// The title has been up for longer than a blink.
    pub fn waited(&self) -> bool {
        self.clock > 0.7
    }
    /// Our own words about keys, with the letters this keyboard has on them.
    pub fn lettered(&self, s: &str) -> String {
        lettered(s, self.azerty)
    }

    pub fn wheel(&mut self, up: bool) {
        match self.pages.last() {
            Some(Page::Journal) => self.scroll(if up { -2 } else { 2 }),
            Some(Page::Reader { leaf, .. }) => {
                if up || leaf + 1 < self.leaves {
                    self.turn(if up { -1 } else { 1 });
                }
            }
            None if self.playing => self.notches += if up { 1 } else { -1 },
            _ => {}
        }
    }

    /// The mouse moved this far, in the units it counts in.
    pub fn motion(&mut self, dx: f32, dy: f32) {
        if self.in_hand() {
            let k = 0.0021 * self.set.mouse;
            self.look += Vec2::new(-dx, if self.set.invert { dy } else { -dy }) * k;
        }
    }

    pub fn point(&mut self, x: f32, y: f32) {
        self.mouse = Vec2::new(x, y);
        self.steady = self.steady.filter(|s| s.1.distance(self.mouse) < 6.0);
        if let Some((i, _)) = self.under() {
            self.sel = i;
        }
    }

    /// The player has gone to another window.
    pub fn focus_lost(&mut self) {
        self.held.clear();
        self.tapped.clear();
        self.stale.clear();
        self.look = Vec2::ZERO;
        if self.in_hand() {
            self.open(Page::Pause);
        }
    }

    /// Q goes round the disciplines you know.
    fn next_art(&self) -> u8 {
        let Some(s) = self.sim.as_ref().filter(|_| self.tapped.contains(&Btn::Key(K::KeyQ))) else { return 0 };
        let at = s.chosen.map_or(0, |a| a as usize);
        let n = Art::ALL.len();
        (1..=n).map(|i| Art::ALL[(at + i) % n]).find(|a| s.knows(*a)).map_or(0, |a| a as u8 + 1)
    }

    fn input(&self) -> Input {
        let on = |b: Btn| (self.held.contains(&b) || self.tapped.contains(&b)) && !self.stale.contains(&b);
        let k = |c: K| on(Btn::Key(c));
        let ax = |a: bool, b: bool| a as i32 as f32 - b as i32 as f32;
        Input {
            mv: Vec2::new(ax(k(K::KeyD) || k(K::ArrowRight), k(K::KeyA) || k(K::ArrowLeft)), ax(k(K::KeyW) || k(K::ArrowUp), k(K::KeyS) || k(K::ArrowDown))),
            look: Vec2::ZERO,
            jump: k(K::Space),
            sprint: k(K::ShiftLeft) || k(K::ShiftRight),
            crouch: k(K::ControlLeft) || k(K::ControlRight) || k(K::KeyC),
            use_: k(K::KeyE) || k(K::Enter),
            cast: on(Btn::Mouse(0)),
            throw: on(Btn::Mouse(1)) || k(K::KeyF),
            pick: [K::Digit1, K::Digit2, K::Digit3, K::Digit4].iter().position(|c| k(*c)).map_or(if k(K::KeyQ) { self.next_art() } else { 0 }, |i| i as u8 + 1),
            wheel: 0,
        }
    }

    // ---- Time ----

    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.arrivals();
        self.lean(dt);
        let hand = self.in_hand();
        let t0 = std::time::Instant::now();
        if hand || (!self.playing && self.sim.is_some()) {
            // After a long hitch, carry on from here instead of racing to catch up.
            self.acc += dt.min(0.1);
            while self.acc >= DT {
                self.acc -= DT;
                let mut inp = if self.playing { self.input() } else { Input::default() };
                inp.look = std::mem::take(&mut self.look);
                inp.wheel = std::mem::take(&mut self.notches).clamp(-8, 8) as i8;
                self.tapped.clear();
                self.tick(inp);
                if self.playing && !self.in_hand() {
                    self.acc = 0.0;
                }
            }
        }
        self.sim_ms = t0.elapsed().as_secs_f32() * 1000.0;
        self.pass(dt, hand);
    }

    /// Larger text makes a larger page, and the arrow would move from under the pointer.
    fn keep_still(&mut self, was: f32) {
        if self.set.text != was && self.steady.is_none() {
            self.steady = Some((was, self.mouse));
        }
    }

    /// A button held on an arrow goes on pressing it, as a key does.
    fn lean(&mut self, dt: f32) {
        const EVERY: f32 = 0.07;
        if !self.held.contains(&Btn::Mouse(0)) || !matches!(self.pages.last(), Some(Page::Settings)) {
            return;
        }
        self.leant += dt.min(0.1);
        if let (true, Some((i, side))) = (self.leant > 0.45 + EVERY, self.under()) {
            // Only what slides; the others would only spin.
            if side != 0 && matches!(i, 4..=6 | 8..=10) {
                self.leant -= EVERY;
                let was = self.set.text;
                self.change(i, side, false);
                self.keep_still(was);
            }
        }
    }

    /// Time going by for everything that is not the world: eyes, words, sound.
    fn pass(&mut self, dt: f32, hand: bool) {
        // Eyes take about a second to get used to a change of light.
        self.eyes = self.sim.as_ref().map(|s| {
            let want = Frame::of(s, 1.0, self.fov(), Vec3::ZERO, Vec2::ZERO).meter();
            self.eyes.map_or(want, |e| e * (want / e).powf(1.0 - (-dt * 2.2).exp()))
        });

        let step = |l: &mut Line| {
            l.left -= dt;
            l.age += dt;
            l.left > 0.0
        };
        self.fresh += dt;
        self.since_told += dt;
        // From the title, the field of view can be seen while it is being set.
        let view = if matches!(self.pages.last(), Some(Page::Settings)) { self.fov() } else { TITLE_VIEW };
        self.view += (view - self.view) * (1.0 - (-dt * 7.0).exp());
        if matches!(self.pages.last(), Some(Page::End)) {
            // The far shore comes back, behind the words.
            self.fade = (self.fade - dt / 9.0).max(0.3);
        }
        if !self.playing || hand {
            self.lines.retain_mut(step);
            for o in [&mut self.card, &mut self.hint] {
                if o.as_mut().is_some_and(|l| !step(l)) {
                    *o = None;
                }
            }
            // Gone past with Q, it was not read, and will be there the next time.
            match (self.reminding, &self.hint) {
                (Some(a), Some(h)) => self.told[a as usize] |= h.age > 3.0,
                _ => self.reminding = None,
            }
            if let Some(e) = &mut self.ending {
                *e += dt;
                self.fade = (*e / 3.5).min(1.0);
                if *e > 4.2 {
                    self.lines.clear();
                    self.open(Page::End);
                }
            } else {
                self.fade = (self.fade - dt / 2.4).max(0.0);
            }
        }
        self.toasts.retain_mut(step);
        self.sounds.extend(self.air());
    }

    /// What the air is doing now.
    fn air(&self) -> Option<Msg> {
        let paused = self.playing && matches!(self.pages.first(), Some(Page::Pause | Page::End));
        self.sim.as_ref().map(|s| Msg::Scene(sound::scene(s, self.set.volume, paused)))
    }

    fn tick(&mut self, inp: Input) {
        let Some(s) = &mut self.sim else { return };
        s.tick(&inp);
        let events = std::mem::take(&mut s.events);
        let going = if s.player.grounded { (s.player.vel.length() / 3.2).min(1.3) } else { 0.0 };
        self.bob += (going - self.bob) * 0.12;
        // Knees give on landing, the more the further it was, and straighten.
        if let Some(speed) = events.iter().find_map(|e| if let Event::Land { speed, .. } = e { Some(*speed) } else { None }) {
            self.dip[2] -= ((speed - 1.5) * 0.011).clamp(0.0, 0.22) * KNEES * std::f32::consts::E;
        }
        let ([_, x, v], k) = (self.dip, (-KNEES * DT).exp());
        let v = v + KNEES * x;
        self.dip = [x, (x + v * DT) * k, (v - KNEES * (x + v * DT)) * k];
        if !self.playing {
            return;
        }
        // A new paper is found and read at once, which is one rustle and not two.
        let read = events.iter().any(|e| matches!(e, Event::Read(_)));
        let cues: Vec<_> = events.iter().filter(|e| !(read && matches!(e, Event::Found(_)))).filter_map(|e| sound::cue(s, e)).collect();
        if !cues.is_empty() {
            // How the place sounds now comes first: what breaks a silence must be heard to.
            self.sounds.push(Msg::Scene(sound::scene(s, self.set.volume, false)));
            self.sounds.extend(cues.into_iter().map(|(c, at)| Msg::Play(c, at)));
        }
        let area = s.player.area;
        let title = s.world.areas[area].title;
        let walked = s.player.pos.distance(self.from);
        // Held in the hand, not by Manus, which has buttons of its own.
        let (held, ignis) = (s.held.is_some() && s.mind.is_none(), !s.world.known.is_empty());
        for e in events {
            match e {
                Event::Say(t) => {
                    self.say(t);
                    self.lines.back_mut().unwrap().answer = inp.use_;
                }
                Event::Echo { text, .. } | Event::Think(text) => {
                    self.say(text);
                    let l = self.lines.back_mut().unwrap();
                    (l.old, l.answer) = (true, inp.use_);
                }
                Event::Chose(a) => {
                    self.fresh = 0.0;
                    self.remind(a);
                }
                Event::Learned(a) => {
                    self.fresh = 0.0;
                    self.show_card(a.name());
                    self.told[a as usize] = false;
                    self.remind(a);
                    if let Some(h) = &mut self.hint {
                        h.left = 14.0;
                    }
                }
                Event::Read(id) => {
                    self.open(Page::Reader { doc: id, leaf: 0 });
                    self.leaves = usize::MAX;
                }
                Event::Found(_) => self.toast("Kept in your journal"),
                Event::Checkpoint => {
                    // Not every time: they can come one on the heels of another.
                    if self.save(false) && self.since_told > 30.0 {
                        self.since_told = 0.0;
                        self.toast("Saved");
                    }
                }
                Event::Finished => {
                    self.save(false);
                    self.ending = Some(0.0);
                }
                _ => {}
            }
        }
        if self.been.insert(area) {
            self.show_card(title);
        }
        // Say each thing once, when it is first of use and what was said before it
        // has been up long enough to read.
        let up = self.hint.as_ref().map_or(f32::MAX, |h| h.age);
        let teach = match self.taught {
            _ if up < 5.0 => None,
            0 => Some("W A S D or the arrow keys to walk, the mouse to look"),
            1 if walked > 5.0 => Some("Shift to run, Space to jump, Ctrl to crouch"),
            2 if walked > 14.0 => Some(if ignis { "E to use what you are looking at, left button to loose an ember" } else { "E to use what you are looking at, J for your journal" }),
            3 if held && self.hint.is_none() => Some("E to put it down, right button to throw it"),
            _ => None,
        };
        if let Some(t) = teach {
            self.taught += 1;
            self.hint = Some(Line::new(&self.lettered(t), 7.0));
            self.reminding = None;
        }
    }

    // ---- What is seen ----

    /// Field of view up and down, in radians.
    pub fn fov(&self) -> f32 {
        2.0 * ((self.set.fov.to_radians() * 0.5).tan() * 9.0 / 16.0).atan()
    }

    pub fn frame(&self) -> Option<Frame<'_>> {
        let s = self.sim.as_ref()?;
        let t = (self.acc / DT).clamp(0.0, 1.0);
        let mut f;
        if self.playing {
            let k = s.prev.stride + (s.player.stride - s.prev.stride) * t;
            let a = k * std::f32::consts::PI;
            let bob = Vec3::new(a.sin() * 0.030, (a.sin().abs() - 0.6) * 0.050, 0.0) * self.bob * self.set.bob * 1.6;
            // The same setting quiets both.
            let dip = (self.dip[0] + (self.dip[1] - self.dip[0]) * t) * (self.set.bob * 2.5).min(1.5);
            let bob = bob + s.player.look_rot().inverse() * s.player.up() * dip;
            // Whoever is asleep, or being led by the arm, is not looking about.
            let look = if s.asleep.is_some() || s.led.is_some() || s.seat.is_some_and(|s| !s.settled()) { Vec2::ZERO } else { self.look };
            f = Frame::of(s, t, self.fov(), bob, look);
        } else {
            // The title looks up the valley, breathing a little.
            f = Frame::of(s, t, self.view, Vec3::ZERO, Vec2::ZERO);
            let e = s.player.eye();
            let (a, b) = ((self.clock * 0.11).sin(), (self.clock * 0.07).cos());
            let look = glam::Quat::from_rotation_y(s.player.yaw + 0.16 + a * 0.012) * glam::Quat::from_rotation_x(0.26 + b * 0.012);
            f.cam = Camera { area: s.player.area, pose: Iso::new(e + Vec3::new(a * 0.12, b * 0.05, 0.0), look), fov: self.view };
        }
        f.fade = f.fade.max(self.fade);
        f.exposure = self.eyes.unwrap_or(f.exposure);
        Some(f)
    }

    /// Where the traveller stands, as the screenshot tool would write it.
    pub fn whereabouts(&self) -> String {
        self.sim.as_ref().map_or("nowhere yet".into(), |s| {
            let (p, e) = (&s.player, s.player.eye());
            format!("{} here:{}:{:.2},{:.2},{:.2}:{:.1}:{:.1}", s.world.name, p.area, e.x, e.y, e.z, p.yaw.to_degrees(), p.pitch.to_degrees())
        })
    }

    /// The place being played in, unless a page is open over it.
    pub fn place(&self) -> Option<&'static str> {
        self.sim.as_ref().filter(|_| self.in_hand()).map(|s| s.world.areas[s.player.area].name)
    }

    /// Average, middle, and slowest-one-in-a-hundred frame, in milliseconds.
    pub fn pace(&self) -> (f32, f32, f32) {
        if self.frames.is_empty() {
            return (0.0, 0.0, 0.0);
        }
        let mut v: Vec<f32> = self.frames.iter().copied().collect();
        v.sort_by(f32::total_cmp);
        (v.iter().sum::<f32>() / v.len() as f32, v[v.len() / 2], v[v.len() * 99 / 100])
    }

    pub fn overlay_lines(&self) -> Vec<String> {
        let (avg, mid, slow) = self.pace();
        let s = &self.stats;
        let mut v = vec![
            format!("{:.0} frames a second, {avg:.1} ms", 1000.0 / avg.max(0.01)),
            format!("middle {mid:.1} ms, slowest hundredth {slow:.1} ms"),
            format!("processor: world {:.1} ms, drawing {:.1} ms", self.sim_ms, self.draw_ms),
        ];
        if let Some([a, b, c]) = s.gpu_ms {
            v.push(format!("graphics: shadows {a:.1} ms, world {b:.1} ms, finish {c:.1} ms"));
        }
        v.extend([
            format!("{} draws, {:.2} M triangles", s.draws, s.tris as f32 / 1e6),
            format!("shadows: {} draws, {:.2} M triangles", s.shadow_draws, s.shadow_tris as f32 / 1e6),
            format!("{} lights, {} places in sight, {:.0} MB", s.lights, s.views, s.vram_mb),
            format!("{} x {}, {}", self.size.0, self.size.1, self.about),
            self.whereabouts(),
            "F4 saves a report".into(),
        ]);
        v
    }
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod menu_tests;

#[cfg(test)]
#[path = "heard.rs"]
mod heard;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pages, scripts};
    use spire_render::ui::Ui;
    use spire_sim::bot::Bot;

    fn game(name: &str) -> Game {
        let d = std::env::temp_dir().join(format!("spire-game-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        Game::new(Store::open(d).unwrap())
    }
    fn tap(g: &mut Game, k: K) {
        g.press(Btn::Key(k), false);
        g.update(1.0 / 60.0);
        g.release(Btn::Key(k));
        g.update(1.0 / 60.0);
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 60.0) as i32 {
            g.update(1.0 / 60.0);
        }
    }
    fn settle(g: &mut Game) {
        let t = std::time::Instant::now();
        while matches!(g.pages.last(), Some(Page::Loading)) || g.sim.is_none() {
            assert!(t.elapsed().as_secs() < 90, "loading never finished");
            std::thread::sleep(std::time::Duration::from_millis(5));
            g.update(0.005);
        }
    }
    fn pick(g: &mut Game, name: &str) {
        let i = g.rows().iter().position(|r| r.0 == name).unwrap_or_else(|| panic!("no \"{name}\" here"));
        while g.sel != i {
            tap(g, K::ArrowDown);
        }
        tap(g, K::Enter);
    }

    #[test]
    fn play_pause_save_and_come_back() {
        let mut g = game("round");
        pick(&mut g, "The test room");
        settle(&mut g);
        assert!(g.in_hand());
        let a = g.sim.as_ref().unwrap().player.pos;
        g.press(Btn::Key(K::KeyW), false);
        run(&mut g, 0.6);
        g.release(Btn::Key(K::KeyW));
        run(&mut g, 0.5);
        let b = g.sim.as_ref().unwrap().player.pos;
        assert!(a.distance(b) > 0.8, "walking did nothing");
        g.motion(120.0, 0.0);
        run(&mut g, 0.1);

        // Looking away pauses, and nothing moves.
        g.press(Btn::Key(K::KeyS), false);
        g.focus_lost();
        assert!(matches!(g.pages.last(), Some(Page::Pause)));
        let d = g.sim.as_ref().unwrap().digest();
        g.motion(500.0, 80.0);
        run(&mut g, 0.5);
        assert_eq!(d, g.sim.as_ref().unwrap().digest());

        pick(&mut g, "Save");
        assert!(g.store.has_save("lab"));
        pick(&mut g, "Go on");
        assert!(g.in_hand());
        run(&mut g, 0.2);
        tap(&mut g, K::Escape);
        pick(&mut g, "Save and return to the title");
        assert!(!g.playing);
        settle(&mut g);
        pick(&mut g, "The test room");
        pick(&mut g, "Carry on from there");
        settle(&mut g);
        assert!(g.in_hand());
        assert!(g.sim.as_ref().unwrap().player.pos.distance(b) < 0.05, "came back somewhere else");
        tap(&mut g, K::Escape);
        pick(&mut g, "Save and leave");
        assert_eq!(g.wants.last(), Some(&Want::Quit));
        std::fs::remove_dir_all(&g.store.dir).unwrap();
    }

    /// The view gives a little on landing, and the world knows nothing of it.
    #[test]
    fn landing_has_some_weight() {
        let mut g = game("land");
        pick(&mut g, "The test room");
        settle(&mut g);
        run(&mut g, 0.5);
        g.press(Btn::Key(K::Space), false);
        let (mut low, mut most) = (0.0f32, 0.0f32);
        for n in 0..120 {
            if n == 3 {
                g.release(Btn::Key(K::Space));
            }
            let was = g.dip[1];
            g.update(1.0 / 60.0);
            (low, most) = (low.min(g.dip[1]), most.max((g.dip[1] - was).abs()));
        }
        assert!((-0.08..-0.02).contains(&low), "knees gave {low} m");
        assert!(most < 0.02, "and {most} m of it in one go");
        assert!(g.dip[1].abs() < 1e-3);
        std::fs::remove_dir_all(&g.store.dir).unwrap();
    }

    /// One save on the heels of another is made, and not announced.
    #[test]
    fn saving_is_mentioned_now_and_then() {
        let mut g = game("said");
        pick(&mut g, "The test room");
        settle(&mut g);
        run(&mut g, 0.5);
        let mut told = 0;
        for n in 0..9 {
            g.sim.as_mut().unwrap().events.push(Event::Checkpoint);
            for f in std::fs::read_dir(&g.store.dir).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().contains("lab")) {
                std::fs::remove_file(f.path()).unwrap();
            }
            g.toasts.clear();
            run(&mut g, 0.1);
            told += g.toasts.iter().any(|t| t.text == "Saved") as u32;
            assert!(g.store.has_save("lab"), "the {n}th was not kept");
            run(&mut g, 2.9);
        }
        assert_eq!(told, 1);
        run(&mut g, 10.0);
        g.sim.as_mut().unwrap().events.push(Event::Checkpoint);
        run(&mut g, 0.1);
        assert!(g.toasts.iter().any(|t| t.text == "Saved"));
        std::fs::remove_dir_all(&g.store.dir).unwrap();
    }

    #[test]
    fn a_damaged_save_is_explained_and_the_older_one_works() {
        let mut g = game("hurt");
        settle(&mut g);
        assert!(!g.rows().iter().any(|r| r.0 == "Continue"));
        pick(&mut g, "Begin");
        settle(&mut g);
        assert!(g.save(false) && g.save(false));
        tap(&mut g, K::Escape);
        pick(&mut g, "Save and return to the title");
        std::fs::write(g.store.dir.join("save-approach.json"), "{\"version\":1,\"wh").unwrap();
        settle(&mut g);
        pick(&mut g, "Continue");
        let Some(Page::Ask { text, .. }) = g.pages.last() else { panic!("said nothing about it") };
        assert!(text.contains("damaged") && text.contains("not been deleted"), "{text}");
        pick(&mut g, "Use the save before it");
        settle(&mut g);
        assert!(g.in_hand());
        assert!(std::fs::read_dir(&g.store.dir).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().contains("damaged")));
        std::fs::remove_dir_all(&g.store.dir).unwrap();
    }

    #[test]
    fn the_key_that_closes_a_letter_does_not_open_it_again() {
        let mut g = game("letter");
        pick(&mut g, "The test room");
        settle(&mut g);
        g.open(Page::Reader { doc: "lab-bench", leaf: 0 });
        g.leaves = 1;
        g.press(Btn::Key(K::KeyE), false);
        assert!(g.in_hand());
        assert!(!g.input().use_, "the same press was used twice");
        g.release(Btn::Key(K::KeyE));
        g.press(Btn::Key(K::KeyE), false);
        assert!(g.input().use_);
        std::fs::remove_dir_all(&g.store.dir).unwrap();
    }

    /// Draw a page and make sure every word is on the screen, on a plate, and
    /// on top of no other word.
    fn tidy(g: &mut Game, ui: &mut Ui, what: &str) {
        let (w, h) = (g.size.0 as f32, g.size.1 as f32);
        ui.begin(w, h);
        pages::draw(g, ui);
        let plates: Vec<_> = ui.marks.iter().filter(|m| m.text.is_none()).map(|m| m.rect).collect();
        let texts: Vec<_> = ui.marks.iter().filter(|m| m.text.as_ref().is_some_and(|t| !t.trim().is_empty())).collect();
        for (i, m) in texts.iter().enumerate() {
            let (r, t) = (m.rect, m.text.as_ref().unwrap());
            assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[2] <= w && r[3] <= h, "{what}: \"{t}\" runs off the screen: {r:?} of {w}x{h}");
            assert!(
                plates.iter().any(|p| r[0] >= p[0] - 0.5 && r[1] >= p[1] - 0.5 && r[2] <= p[2] + 0.5 && r[3] <= p[3] + 0.5),
                "{what}: \"{t}\" is not wholly on a plate: {r:?} of {w}x{h}"
            );
            for o in &texts[i + 1..] {
                let q = o.rect;
                let over = (r[2].min(q[2]) - r[0].max(q[0])).min(r[3].min(q[3]) - r[1].max(q[1]));
                assert!(over < 1.5, "{what}: \"{t}\" and \"{}\" overlap by {over:.1} px at {w}x{h}", o.text.as_ref().unwrap());
            }
            for c in t.chars() {
                assert!(ui.fonts.font(m.face).lookup_glyph_index(c) != 0, "{what}: {:?} has no \"{c}\"", m.face);
            }
        }
    }

    #[test]
    fn words_always_fit() {
        let mut g = game("fit");
        pick(&mut g, "The test room");
        settle(&mut g);
        g.monitors = vec!["2: Generic PnP Monitor, 3840 x 2160".into()];
        g.about = "NVIDIA GeForce RTX 4070 Laptop GPU, Vulkan, high".into();
        let ids: Vec<&'static str> = words::DOCS.iter().map(|d| d.id).collect();
        g.sim.as_mut().unwrap().journal = ids.iter().map(|s| s.to_string()).collect();
        for a in Art::ALL {
            g.sim.as_mut().unwrap().flags.insert(a.flag().into());
        }
        let mut ui = Ui::new();
        for size in [(1920, 1080), (1280, 720), (640, 400), (800, 600), (2560, 1080), (1024, 1366), (3840, 2160)] {
            for text in [0.8, 1.0, 1.6] {
                g.size = size;
                g.set.text = text;
                let tag = |s: &str| format!("{s} at text {text}");
                g.overlay = false;
                for p in [Page::Title, Page::Loading, Page::Pause, Page::Settings, Page::Controls, Page::Journal, Page::End] {
                    g.pages = vec![p.clone()];
                    for sel in [0, 9, 99] {
                        (g.sel, g.follow) = (sel, true);
                        tidy(&mut g, &mut ui, &tag(&format!("{p:?}")));
                    }
                }
                // Before there is any picture, with the line that says so.
                let sim = g.sim.take();
                (g.pages, g.clock) = (vec![Page::Title], 5.0);
                tidy(&mut g, &mut ui, &tag("starting"));
                g.sim = sim;
                g.pages = vec![ask("Continue", "Your saved game is damaged and could not be read. It has not been deleted. It is still in the saves folder, now named save-approach.damaged-1790000000.json.\n\nThe save before it is in good order.".into(), &[("Use the save before it", Act::Older(HOME)), ("Go back", Act::Back)])];
                tidy(&mut g, &mut ui, &tag("a question"));
                for id in &ids {
                    let mut leaf = 0;
                    loop {
                        g.pages = vec![Page::Reader { doc: id, leaf }];
                        tidy(&mut g, &mut ui, &tag(id));
                        leaf += 1;
                        if leaf >= g.leaves {
                            break;
                        }
                    }
                }
                g.pages.clear();
                g.overlay = true;
                g.say("There is writing here. You would need a light to make it out. There is writing here. You would need a light to make it out. There is writing here.");
                g.hint = Some(Line { age: 1.0, ..Line::new(&lesson(Art::Gravitas, g.sim.as_ref().unwrap()), 5.0) });
                g.toast("Kept in your journal");
                g.toast("The game could not be saved. The log says why.");
                tidy(&mut g, &mut ui, &tag("playing"));
                g.toasts.clear();
                g.lines.clear();
                g.hint = None;
                g.overlay = false;
                g.show_card("The Porter's Hall");
                g.card.as_mut().unwrap().age = 1.5;
                tidy(&mut g, &mut ui, &tag("a place name"));
                g.card = None;
            }
        }
        std::fs::remove_dir_all(&g.store.dir).unwrap();
    }

    /// Everything anyone can say or be told uses letters the fonts have, and
    /// spoken lines fit at the foot of the screen.
    #[test]
    fn every_line_in_every_place_can_be_shown() {
        let mut g = game("lines");
        g.pages.clear();
        g.playing = true;
        g.sim = None;
        let mut ui = Ui::new();
        for name in ["lab", "felling", "approach"] {
            let w = build(name).unwrap();
            let mut all: Vec<String> = w.rules.iter().map(|v| v.text.to_string()).collect();
            all.extend(w.tuned.iter().flat_map(|t| [t.deaf.to_string(), t.faint.to_string()]));
            all.extend(w.nodes.iter().map(|n| n.sung.to_string()));
            all.extend(w.damp.iter().map(|d| d.text.to_string()).chain(w.penned.iter().map(|c| c.text.to_string())));
            all.extend(w.echoes.iter().flat_map(|e| e.lines.iter().map(|s| s.to_string())));
            all.extend(w.circles.iter().flat_map(|c| c.thoughts.iter().map(|s| s.to_string())));
            for a in &w.areas {
                all.extend(a.triggers.iter().map(|t| t.text.to_string()));
                for t in &a.interacts {
                    all.push(t.prompt.into());
                    if let spire_sim::level::Verb::Listen(l) = &t.verb {
                        all.extend(l.iter().map(|s| s.to_string()));
                    }
                }
            }
            all.retain(|s| !s.is_empty());
            all.sort();
            all.dedup();
            assert!(name != "approach" || all.len() > 150, "only {} lines in {name}", all.len());
            for s in all {
                for size in [(1280, 720), (640, 400)] {
                    g.size = size;
                    g.set.text = 1.6;
                    g.say(&s);
                    tidy(&mut g, &mut ui, name);
                }
            }
        }
        std::fs::remove_dir_all(&g.store.dir).unwrap();
    }

    /// The scripted player's walk through the whole tower, gone through again in
    /// the game itself: words, saves, letters and the end page. With
    /// SPIRE_TOUR=folder it also takes pictures of what the player sees, from step
    /// SPIRE_TOUR_FROM on.
    #[test]
    fn the_whole_tower_is_played_through_the_game() {
        let shown = played(HOME, scripts::whole, 360);
        assert!(shown > 60, "only {shown} things were said");
    }

    /// And the newest floor by itself, which is a game of its own as well.
    #[test]
    fn the_greenwood_is_played_through_the_game() {
        played(WOOD, scripts::felling::all, 240);
    }

    /// Play a script through the game, with a picture every so many steps, and
    /// say how many different things were said.
    fn played(home: &'static str, script: fn(&mut Bot) -> Result<(), String>, every: usize) -> usize {
        let mut b = Bot::new(Sim::new(build(home).unwrap()));
        script(&mut b).unwrap();

        let dir = std::env::var_os("SPIRE_TOUR").map(std::path::PathBuf::from);
        let from = std::env::var("SPIRE_TOUR_FROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut r = dir.as_ref().map(|d| {
            std::fs::create_dir_all(d).unwrap();
            crate::shot::renderer(spire_render::Quality::level(2)).unwrap()
        });
        let mut g = game(&format!("tour-{home}"));
        g.worlds.push(b.sim.world.clone());
        g.size = (960, 540);
        g.go(home, Start::New);
        settle(&mut g);
        // `settle` lets time go by; begin again from the very start.
        g.sim = Some(Sim::new(b.sim.world.clone()));
        g.pages.clear();
        assert!(g.playing);
        if let Some(r) = &mut r {
            r.set_world(&b.sim.world);
        }
        let mut ui = Ui::new();
        let (mut last, mut due, mut said, mut open) = (0, usize::MAX, String::new(), false);
        let (mut shown, mut places_seen) = (HashSet::new(), String::new());
        for (n, i) in b.did.iter().enumerate() {
            g.tick(*i);
            g.pass(DT, true);
            let page = !g.pages.is_empty();
            // What is new on the screen: caught once it has had time to appear.
            let new = [g.lines.back(), g.card.as_ref(), g.hint.as_ref()].into_iter().flatten().map(|l| l.text.clone()).collect::<Vec<_>>().join("/");
            if new != said {
                due = if new.is_empty() { usize::MAX } else { n + 75 };
                said = new;
            }
            if n % 30 == 0 || page {
                tidy(&mut g, &mut ui, "on the way");
            }
            if let (Some(r), true) = (&mut r, n >= from && (page && !open || n == due || n > last + every)) {
                (last, due) = (n, usize::MAX);
                let (w, h) = g.size;
                // Reflections come from the picture before.
                for _ in 0..2 {
                    r.ui.begin(w as f32, h as f32);
                    pages::draw(&mut g, &mut r.ui);
                    let px = r.snapshot(w, h, g.frame().as_ref());
                    let s = g.sim.as_ref().unwrap();
                    let name = format!("{n:05}-{}.png", s.world.areas[s.player.area].name);
                    crate::shot::save_png(&dir.as_ref().unwrap().join(name), w, h, &px).unwrap();
                }
                let line = format!("{n:05} {} eyes {:.2}\n", g.whereabouts(), g.eyes.unwrap_or(0.0));
                places_seen.push_str(&line);
            }
            for l in g.lines.iter() {
                if !shown.contains(&l.text) {
                    shown.insert(l.text.clone());
                }
            }
            open = page;
            if page && g.ending.is_none() {
                g.pages.clear();
            }
        }
        for _ in 0..400 {
            g.pass(DT, true);
        }
        if let Some(d) = &dir {
            std::fs::write(d.join("where.txt"), places_seen).unwrap();
        }
        assert!(matches!(g.pages.last(), Some(Page::End)), "nothing ended it: {:?}", g.pages);
        tidy(&mut g, &mut ui, "the end");
        assert_eq!(b.sim.digest(), g.sim.as_ref().unwrap().digest(), "the same keys gave a different game");
        assert!(g.store.has_save(home));
        std::fs::remove_dir_all(&g.store.dir).unwrap();
        shown.len()
    }
}
