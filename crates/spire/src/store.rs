//! Settings and saved games on disk.
//!
//! Files are written whole to a new name and then swapped in, so a power cut
//! leaves either the old file or the new one. A file that cannot be read is
//! moved aside and reported, never deleted.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use spire_sim::sim::Saved;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Display {
    Windowed,
    Borderless,
    Fullscreen,
}

/// Below this, words over the sea or a bright window cannot be read.
pub const PALEST: f32 = 0.55;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub display: Display,
    /// What F11 goes back to from a window: the kind of full screen last chosen.
    pub full: Display,
    /// Which screen, counted from 0. Until one is chosen, the main one.
    pub monitor: Option<usize>,
    /// 1 is the middle.
    pub mouse: f32,
    pub invert: bool,
    /// Degrees across a 16:9 screen.
    pub fov: f32,
    pub bob: f32,
    pub volume: f32,
    pub quality: u8,
    pub text: f32,
    /// How dark the plates behind words are.
    pub plates: f32,
    pub vsync: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { display: Display::Borderless, full: Display::Borderless, monitor: None, mouse: 1.0, invert: false, fov: 90.0, bob: 0.4, volume: 0.8, quality: 2, text: 1.0, plates: 0.75, vsync: true }
    }
}

impl Settings {
    /// Bring hand-edited nonsense back into range.
    pub fn tidy(mut self) -> Settings {
        let fix = |v: f32, lo: f32, hi: f32, or: f32| if v.is_finite() { v.clamp(lo, hi) } else { or };
        let d = Settings::default();
        self.mouse = fix(self.mouse, 0.1, 4.0, d.mouse);
        self.fov = fix(self.fov, 65.0, 115.0, d.fov);
        self.bob = fix(self.bob, 0.0, 1.0, d.bob);
        self.volume = fix(self.volume, 0.0, 1.0, d.volume);
        self.text = fix(self.text, 0.8, 1.6, d.text);
        self.plates = fix(self.plates, PALEST, 1.0, d.plates);
        if self.display != Display::Windowed || self.full == Display::Windowed {
            self.full = if self.display == Display::Windowed { d.full } else { self.display };
        }
        self.quality = self.quality.min(2);
        self
    }
}

#[derive(Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    /// Seconds since 1970.
    when: u64,
    game: Saved,
}
const VERSION: u32 = 1;

/// What came of looking for a file.
#[derive(Debug)]
pub enum Found<T> {
    Nothing,
    Good(T),
    /// The file was unreadable and has been moved to the path given. If the
    /// copy from the save before it was readable, here it is.
    Damaged { why: String, moved: Option<PathBuf>, older: Option<T> },
    /// The file is not there, moved aside earlier perhaps, but the copy from the
    /// save before it is, and can be read.
    Older(T),
}

pub struct Store {
    pub dir: PathBuf,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Where this computer keeps such things.
pub fn home() -> PathBuf {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(d) = var("SPIRE_DATA") {
        return d;
    }
    if cfg!(windows) {
        if let Some(d) = var("APPDATA") {
            return d.join("TheSpire");
        }
    } else if let Some(d) = var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share"))) {
        return d.join("the-spire");
    }
    std::env::temp_dir().join("the-spire")
}

impl Store {
    pub fn open(dir: PathBuf) -> Result<Store, String> {
        for d in ["", "logs", "reports", "pictures"] {
            let p = dir.join(d);
            std::fs::create_dir_all(&p).map_err(|e| format!("The folder for saved games could not be made.\n\n{}\n{e}", p.display()))?;
        }
        Ok(Store { dir })
    }

    /// A name for a file that is to be kept out of the way.
    fn aside(&self, name: &str, why: &str) -> Option<PathBuf> {
        let stem = name.trim_end_matches(".json");
        (0..100).map(|i| self.dir.join(format!("{stem}.{why}-{}.json", now() + i))).find(|p| !p.exists())
    }

    fn write(&self, name: &str, text: &str, keep: bool) -> Result<(), String> {
        let (to, tmp) = (self.dir.join(name), self.dir.join(format!("{name}.new")));
        let go = || -> std::io::Result<()> {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
            drop(f);
            let before = self.dir.join(format!("{name}.before"));
            if keep && to.exists() {
                let _ = std::fs::copy(&to, before);
            } else if keep && before.exists() {
                // A new game after a damaged save: the copy is all that is left of
                // the old one, and the next save but one would write over it.
                if let Some(p) = self.aside(name, "earlier") {
                    let _ = std::fs::rename(before, p);
                }
            }
            std::fs::rename(&tmp, &to)
        };
        go().map_err(|e| format!("{}: {e}", to.display()))
    }

    fn read<T>(&self, name: &str, parse: impl Fn(&str) -> Result<T, String>) -> Found<T> {
        let path = self.dir.join(name);
        let load = |p: &Path| -> Result<T, String> {
            let b = std::fs::read(p).map_err(|e| e.to_string())?;
            parse(std::str::from_utf8(&b).map_err(|_| "it is not text".to_string())?)
        };
        let put_by = |p: &Path| self.aside(name, "damaged").filter(|to| std::fs::rename(p, to).is_ok());
        let before = self.dir.join(format!("{name}.before"));
        // One that cannot be read either is no use to offer, now or next time.
        let older = || match before.exists().then(|| load(&before)) {
            Some(Err(why)) => {
                log::error!("the save before it is damaged too: {why}");
                Some(Err((why, put_by(&before))))
            }
            v => v.map(|v| v.map_err(|why| (why, None))),
        };
        if !path.exists() {
            return match older() {
                Some(Ok(v)) => Found::Older(v),
                Some(Err((why, moved))) => Found::Damaged { why, moved, older: None },
                None => Found::Nothing,
            };
        }
        match load(&path) {
            Ok(v) => Found::Good(v),
            Err(why) => {
                let moved = put_by(&path);
                Found::Damaged { why, moved, older: older().and_then(|v| v.ok()) }
            }
        }
    }

    pub fn settings(&self) -> Found<Settings> {
        self.read("settings.json", |s| {
            let mut set = from_json::<Settings>(s)?;
            // Before there was a main screen to start on, the first in the list was
            // written down without anybody having chosen it. Those files have no `full`.
            if set.monitor == Some(0) && !s.contains("\"full\"") {
                set.monitor = None;
            }
            Ok(set.tidy())
        })
    }
    pub fn keep_settings(&self, s: &Settings) -> Result<(), String> {
        self.write("settings.json", &serde_json::to_string_pretty(s).unwrap(), false)
    }

    fn save_name(world: &str) -> String {
        format!("save-{world}.json")
    }
    fn before(world: &str) -> String {
        format!("save-{world}.json.before")
    }
    /// There is a game to go on with, if only the copy from the save before.
    pub fn has_save(&self, world: &str) -> bool {
        self.dir.join(Self::save_name(world)).exists() || self.dir.join(Self::before(world)).exists()
    }
    /// Put the copy from the save before in the place of one that is gone.
    pub fn use_older(&self, world: &str) -> std::io::Result<()> {
        std::fs::copy(self.dir.join(Self::before(world)), self.dir.join(Self::save_name(world))).map(|_| ())
    }
    /// Minutes since the last save.
    pub fn since_save(&self, world: &str) -> Option<u64> {
        let t = std::fs::metadata(self.dir.join(Self::save_name(world))).ok()?.modified().ok()?;
        Some(SystemTime::now().duration_since(t).ok()?.as_secs() / 60)
    }
    pub fn save(&self, g: &Saved) -> Result<(), String> {
        let f = SaveFile { version: VERSION, when: now(), game: g.clone() };
        self.write(&Self::save_name(&g.world), &serde_json::to_string(&f).map_err(|e| e.to_string())?, true)
    }
    pub fn load(&self, world: &str) -> Found<Saved> {
        self.read(&Self::save_name(world), |s| {
            let f: SaveFile = from_json(s)?;
            if f.version > VERSION {
                return Err("it was written by a newer version of the game".into());
            }
            if f.game.world != world {
                return Err(format!("it belongs to \"{}\"", f.game.world));
            }
            Ok(f.game)
        })
    }
}

fn from_json<T: DeserializeOwned>(s: &str) -> Result<T, String> {
    serde_json::from_str(s).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use spire_sim::{places, sim::Sim};
    use std::sync::Arc;

    fn temp(name: &str) -> Store {
        let d = std::env::temp_dir().join(format!("spire-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        Store::open(d).unwrap()
    }

    #[test]
    fn saves_come_back_the_same() {
        let s = temp("same");
        let mut sim = Sim::new(Arc::new(places::by_name("lab").unwrap()));
        for _ in 0..30 {
            sim.tick(&Default::default());
        }
        assert!(matches!(s.load("lab"), Found::Nothing));
        s.save(&sim.save()).unwrap();
        let Found::Good(g) = s.load("lab") else { panic!("the save was not good") };
        assert_eq!(Sim::load(sim.world.clone(), &g).unwrap().digest(), sim.digest());
        std::fs::remove_dir_all(&s.dir).unwrap();
    }

    #[test]
    fn a_damaged_save_is_kept_and_reported() {
        let s = temp("damaged");
        let sim = Sim::new(Arc::new(places::by_name("lab").unwrap()));
        s.save(&sim.save()).unwrap();
        s.save(&sim.save()).unwrap();
        let p = s.dir.join("save-lab.json");
        let whole = std::fs::read(&p).unwrap();
        for bad in [&whole[..whole.len() / 2], &b""[..], &[0xffu8, 0xfe, 0, 1][..], &b"{\"version\":99,\"when\":0}"[..], &b"[]"[..]] {
            std::fs::write(&p, bad).unwrap();
            let Found::Damaged { why, moved, older } = s.load("lab") else { panic!("the damage was not noticed") };
            assert!(!why.is_empty());
            assert_eq!(std::fs::read(moved.expect("it was kept")).unwrap(), bad, "the damaged file was altered");
            assert!(older.is_some(), "the copy before it was not offered");
            // The copy is still a game to go on with, however often one looks.
            assert!(s.has_save("lab"));
            assert!(matches!(s.load("lab"), Found::Older(_)));
        }
        std::fs::remove_dir_all(&s.dir).unwrap();
    }

    #[test]
    fn settings_survive_nonsense() {
        let s = temp("settings");
        assert!(matches!(s.settings(), Found::Nothing));
        std::fs::write(s.dir.join("settings.json"), r#"{"fov": 900, "text": -3, "quality": 77, "unknown": true}"#).unwrap();
        let Found::Good(g) = s.settings() else { panic!() };
        assert_eq!((g.fov, g.text, g.quality), (115.0, 0.8, 2));
        // What was allowed before the lower limit was raised is lifted to it.
        std::fs::write(s.dir.join("settings.json"), r#"{"plates": 0.3, "display": "Fullscreen"}"#).unwrap();
        let Found::Good(g) = s.settings() else { panic!() };
        assert_eq!((g.plates, g.full), (PALEST, Display::Fullscreen));
        // The first screen, in a file from before it could be left to the computer.
        for (text, screen) in [(r#"{"monitor": 0}"#, None), (r#"{"monitor": 1}"#, Some(1)), (r#"{"monitor": 0, "full": "Borderless"}"#, Some(0))] {
            std::fs::write(s.dir.join("settings.json"), text).unwrap();
            let Found::Good(g) = s.settings() else { panic!() };
            assert_eq!(g.monitor, screen, "{text}");
        }
        std::fs::write(s.dir.join("settings.json"), "fov = 90").unwrap();
        assert!(matches!(s.settings(), Found::Damaged { .. }));
        let mine = Settings { mouse: 1.7, invert: true, ..Default::default() };
        s.keep_settings(&mine).unwrap();
        let Found::Good(g) = s.settings() else { panic!() };
        assert_eq!(g, mine);
        std::fs::remove_dir_all(&s.dir).unwrap();
    }

    #[test]
    fn the_last_copy_of_a_game_is_never_written_over() {
        let s = temp("last-copy");
        let mut sim = Sim::new(Arc::new(places::by_name("lab").unwrap()));
        let begin = sim.save();
        for _ in 0..90 {
            sim.tick(&spire_sim::player::Input { mv: glam::Vec2::Y, ..Default::default() });
        }
        let far = sim.save();
        s.save(&far).unwrap();
        s.save(&far).unwrap();
        std::fs::write(s.dir.join("save-lab.json"), "{").unwrap();
        assert!(matches!(s.load("lab"), Found::Damaged { older: Some(_), .. }));
        // Begin again, and save twice.
        s.save(&begin).unwrap();
        s.save(&begin).unwrap();
        let kept = std::fs::read_dir(&s.dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.to_string_lossy().contains(".earlier-")).expect("the old game was written over");
        std::fs::rename(kept, s.dir.join("save-lab.json")).unwrap();
        let Found::Good(g) = s.load("lab") else { panic!("the old game cannot be read") };
        assert_eq!(Sim::load(sim.world.clone(), &g).unwrap().digest(), sim.digest());
        // With both spoilt there is nothing to offer, and both are still there.
        std::fs::write(s.dir.join("save-lab.json"), "{").unwrap();
        std::fs::write(s.dir.join("save-lab.json.before"), "[").unwrap();
        assert!(matches!(s.load("lab"), Found::Damaged { older: None, .. }));
        assert!(!s.has_save("lab"));
        assert!(matches!(s.load("lab"), Found::Nothing));
        assert_eq!(std::fs::read_dir(&s.dir).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().contains(".damaged-")).count(), 3);
        std::fs::remove_dir_all(&s.dir).unwrap();
    }
}
