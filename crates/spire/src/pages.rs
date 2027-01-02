//! How the pages look: words on soft dark plates, and nothing else.

use crate::game::{how, Act, Game, Page, WOOD};
use spire_render::scene::ANSWERS;
use spire_render::text::Face;
use spire_render::ui::{Align, Rgba, Ui};
use spire_sim::level::Art;
use spire_sim::sim::Sim;
use spire_sim::words::{self, Kind};

const WORDS: Rgba = [0.86, 0.80, 0.70, 1.0];
const DIM: Rgba = [0.42, 0.39, 0.34, 1.0];
/// Words that are not being said now.
const OLD: Rgba = [0.62, 0.80, 0.70, 1.0];
const WARM: Rgba = [1.0, 0.66, 0.30, 1.0];
/// Names of what is known but not in hand: quieter, and still to be read.
const RESTING: Rgba = [0.62, 0.58, 0.50, 1.0];

const CONTROLS: &[(&str, &str)] = &[
    ("W A S D or arrows", "Walk"),
    ("Mouse", "Look"),
    ("Shift", "Run"),
    ("Space", "Jump"),
    ("Ctrl or C", "Crouch"),
    ("E", "Read, pick up, put down, light, ring"),
    ("Left button", "Use the discipline in hand, once you have one"),
    ("Right button or F", "Its second use, or throw what you carry"),
    ("1 to 4, Q or wheel", "Choose a discipline, once you have several"),
    ("J", "Journal"),
    ("Esc", "Pause"),
    ("F5", "Save"),
    ("F11", "Window or full screen"),
    ("F12", "Take a picture"),
    ("F3", "Show how fast the game is running"),
    ("F4", "Save a report to send back"),
];

struct Pen<'a> {
    ui: &'a mut Ui,
    w: f32,
    h: f32,
    /// One unit is a pixel on a screen 1080 high, times the text size.
    s: f32,
    dark: f32,
    /// Where words at the foot of the screen already are.
    busy: Vec<[f32; 4]>,
}

fn faded(c: Rgba, a: f32) -> Rgba {
    [c[0], c[1], c[2], c[3] * a]
}

impl Pen<'_> {
    fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, a: f32) {
        let soft = 26.0 * self.s;
        self.ui.plate(x, y, w, h, 6.0 * self.s, soft, [0.006, 0.006, 0.008, self.dark * a]);
    }
    fn wrap(&self, f: Face, px: f32, s: &str, max: f32) -> Vec<String> {
        self.ui.wrap(f, px, s, max)
    }
    fn width(&self, f: Face, px: f32, s: &str) -> f32 {
        self.ui.width(f, px, s)
    }
    /// How wide a column of keys is, with the gap after it, and what they do.
    fn column(&self, px: f32, keys: &[(String, String)]) -> (f32, f32) {
        let widest = |f: fn(&(String, String)) -> &String| keys.iter().map(|k| self.width(Face::Regular, px * 0.86, f(k))).fold(0.0, f32::max);
        (widest(|k| &k.0) + px, widest(|k| &k.1))
    }
    /// Lines of words on a plate, centred on x, with `y` the top or the foot.
    fn block(&mut self, lines: &[String], face: Face, px: f32, x: f32, y: f32, foot: bool, c: Rgba, a: f32) -> f32 {
        let lh = px * 1.34;
        let w = lines.iter().map(|l| self.width(face, px, l)).fold(0.0, f32::max);
        let (pw, ph) = (w + px * 1.3, lines.len() as f32 * lh + px * 0.62);
        let left = (x - pw * 0.5).clamp(2.0, (self.w - pw - 2.0).max(2.0));
        let top = if foot { y - ph } else { y };
        self.plate(left, top, pw, ph, a);
        self.busy.push([left, top, left + pw, top + ph]);
        for (i, l) in lines.iter().enumerate() {
            self.ui.text(face, px, left + pw * 0.5, top + px * 0.31 + lh * (i as f32 + 0.76), Align::Center, faded(c, a), l);
        }
        ph
    }
    /// Where the top of something this wide and tall can go without touching the
    /// words already there: the place nearest to `top`. None on a full screen.
    fn free(&self, x: f32, top: f32, w: f32, h: f32, gap: f32) -> Option<f32> {
        let clear = |y: f32| self.busy.iter().all(|b| b[2] <= x - gap || b[0] >= x + w + gap || b[3] <= y - gap + 0.1 || b[1] >= y + h + gap - 0.1);
        let beside = self.busy.iter().flat_map(|b| [b[1] - h - gap, b[3] + gap]);
        std::iter::once(top)
            .chain(beside)
            .filter(|y| *y >= 2.0 && y + h <= self.h - 2.0 && clear(*y))
            .min_by(|a, b| (a - top).abs().total_cmp(&(b - top).abs()))
    }
}

/// In at the start, out at the end.
fn ease(age: f32, left: f32) -> f32 {
    (age / 0.35).min(left / 0.7).clamp(0.0, 1.0)
}

pub fn draw(g: &mut Game, ui: &mut Ui) {
    once(g, ui);
    // The sheet of letters was full and began again half-way through the page.
    if std::mem::take(&mut ui.atlas.again) {
        let (w, h) = (ui.w, ui.h);
        ui.begin(w, h);
        once(g, ui);
        ui.atlas.again = false;
    }
}

fn once(g: &mut Game, ui: &mut Ui) {
    let (w, h) = (g.size.0 as f32, g.size.1 as f32);
    let unit = (h / 1080.0).min(w / 1500.0).max(0.5);
    if !matches!(g.pages.last(), Some(Page::Settings)) {
        g.steady = None;
    }
    let mut p = Pen { ui, w, h, s: unit * g.steady.map_or(g.set.text, |s| s.0), dark: g.set.plates, busy: vec![] };
    g.hot.clear();
    // A plate is there to darken a picture. Over black it would be the lightest thing.
    if !matches!(g.pages.last(), None | Some(Page::Loading)) {
        p.dark *= if g.sim.is_none() { 0.0 } else { 1.0 - g.fade };
    }
    match g.pages.last().cloned() {
        None => {
            // First, so that nothing else is put where they are.
            toasts(g, &mut p);
            hud(g, &mut p);
        }
        Some(Page::Reader { doc, leaf }) => reader(g, &mut p, doc, leaf),
        Some(Page::Loading) => {
            let px = 30.0 * p.s;
            let (x, y) = (p.w * 0.5, p.h * 0.5);
            p.block(&["Building the place...".into()], Face::Regular, px, x, y, false, WORDS, 1.0);
        }
        Some(page) => menu(g, &mut p, &page),
    }
    if !g.pages.is_empty() {
        toasts(g, &mut p);
    }
    if g.overlay {
        overlay(g, &mut p, unit);
    }
}

fn toasts(g: &Game, p: &mut Pen) {
    let px = 24.0 * p.s;
    let mut y = p.h * 0.03;
    let most = p.w * if g.overlay { 0.34 } else { 0.6 };
    for t in &g.toasts {
        let l = p.wrap(Face::Regular, px, &t.text, most);
        let w = l.iter().map(|s| p.width(Face::Regular, px, s)).fold(0.0, f32::max) + px * 1.3;
        let x = p.w - w * 0.5 - p.w * 0.02;
        y += p.block(&l, Face::Regular, px, x, y, false, WORDS, ease(t.age, t.left)) + px * 0.3;
    }
}

fn hud(g: &Game, p: &mut Pen) {
    let Some(s) = &g.sim else {
        if let Some(l) = g.lines.back() {
            subtitle(p, &l.text, l.old, ease(1.0, l.left), 0.0);
        }
        return;
    };
    // The smallest mark that still says where you are looking.
    let r = (1.6 * p.h / 1080.0).max(1.0);
    p.ui.rect(p.w * 0.5 - r, p.h * 0.5 - r, r * 2.0, r * 2.0, [0.9, 0.86, 0.78, 0.45]);

    let mut used = 0.0;
    if let Some(l) = &g.hint {
        let px = 25.0 * p.s;
        let lines = p.wrap(Face::Regular, px, &l.text, p.w * 0.8);
        used = p.block(&lines, Face::Regular, px, p.w * 0.5, p.h * 0.95, true, WORDS, ease(l.age, l.left)) + px * 0.4;
    }
    if let Some(l) = g.lines.back() {
        subtitle(p, &l.text, l.old, ease(l.age, l.left), used);
    }
    if let Some(c) = &g.card {
        let px = 62.0 * p.s;
        let a = ((c.age - 0.8) / 1.2).min(c.left / 1.6).clamp(0.0, 1.0);
        let w = p.width(Face::Regular, px, &c.text);
        let (left, top) = (p.w * 0.5 - w * 0.5 - px * 0.6, p.h * 0.24 - px);
        p.plate(left, top, w + px * 1.2, px * 1.5, a);
        p.busy.push([left, top, left + w + px * 1.2, top + px * 1.5]);
        p.ui.text(Face::Regular, px, p.w * 0.5, p.h * 0.24, Align::Center, faded(WORDS, a), &c.text);
    }

    // What E would do is said whatever else is being said, except in the moment
    // after E has been answered.
    let answered = g.lines.back().is_some_and(|l| l.answer && l.age < 1.5);
    if let Some((words, at)) = s.offer().filter(|_| !answered) {
        let e = &s.player;
        let v = e.look_rot().inverse() * (at - e.eye());
        if v.z < -0.02 {
            let ty = (g.fov() * 0.5).tan();
            let x = p.w * 0.5 + v.x / -v.z / ty * p.h * 0.5;
            let y = p.h * 0.5 - v.y / -v.z / ty * p.h * 0.5;
            let px = 25.0 * p.s;
            let kw = p.width(Face::Bold, px, "E") + px * 0.55;
            let w = p.width(Face::Regular, px, &words) + kw;
            let pw = w + px * 1.2;
            let left = (x - pw * 0.5).clamp(p.w * 0.02, (p.w * 0.98 - pw).max(0.0));
            let top = (y + p.h * 0.045).clamp(p.h * 0.05, p.h * 0.80 - px * 1.7);
            let top = p.free(left, top, pw, px * 1.7, px * 0.35).unwrap_or(top);
            p.plate(left, top, pw, px * 1.7, 1.0);
            p.busy.push([left, top, left + pw, top + px * 1.7]);
            p.ui.text(Face::Bold, px, left + px * 0.6, top + px * 1.13, Align::Left, WARM, "E");
            p.ui.text(Face::Regular, px, left + px * 0.6 + kw, top + px * 1.13, Align::Left, WORDS, &words);
        }
    }
    disciplines(g, s, p);
}

/// What you know, in the corner, and which of it is in hand.
fn disciplines(g: &Game, s: &Sim, p: &mut Pen) {
    let mine: Vec<Art> = Art::ALL.into_iter().filter(|a| s.knows(*a)).collect();
    if mine.is_empty() {
        return;
    }
    // Plain for a moment after a change, and then out of the way.
    let mut a = 0.8 + 0.2 * (1.0 - (g.fresh - 2.5) / 1.5).clamp(0.0, 1.0);
    // While things show what they answer to, the names are in the same colours.
    let asked = s.sensed.map_or(0.0, |age| ((age * 3.0).min(1.0) * ((6.0 - age) / 1.5).min(1.0)).max(0.0));
    a += (1.0 - a) * asked;
    let px = 25.0 * p.s;
    let small = px * 0.86;
    let gap = px * 0.9;
    let word = |p: &Pen, a: Art| (p.width(Face::Regular, small, "3") + px * 0.28, p.width(Face::Regular, px, a.name()));
    let w: f32 = mine.iter().map(|a| word(p, *a)).map(|(k, n)| k + n).sum::<f32>() + gap * (mine.len() - 1) as f32;
    let (pw, ph) = (w + px * 1.2, px * 1.6);
    let x = p.w * 0.98 - pw;
    // Above whatever is being said there.
    let Some(y) = p.free(x, p.h * 0.965 - ph, pw, ph, px * 0.4) else { return };
    p.plate(x, y, pw, ph, a);
    let mut at = x + px * 0.6;
    for m in mine {
        let on = s.chosen == Some(m);
        let (k, n) = word(p, m);
        let c = ANSWERS[m as usize].lerp(glam::Vec3::ONE, 0.15);
        let c = [c.x, c.y, c.z, 1.0];
        let tint = |from: Rgba| faded(std::array::from_fn(|i| from[i] + (c[i] - from[i]) * asked), a);
        let base = y + px * 1.02;
        p.ui.text(Face::Regular, small, at, base, Align::Left, tint(if on { WARM } else { RESTING }), ["1", "2", "3", "4"][m as usize]);
        p.ui.text(Face::Regular, px, at + k, base, Align::Left, tint(if on { WORDS } else { RESTING }), m.name());
        if on {
            p.ui.rect(at, y + px * 1.30, k + n, (px * 0.08).max(1.5), tint(WARM));
        }
        at += k + n + gap;
    }
}

fn subtitle(p: &mut Pen, s: &str, old: bool, a: f32, up: f32) {
    let px = 31.0 * p.s;
    let face = if old { Face::Italic } else { Face::Regular };
    let most = (p.w * 0.62).max(px * 12.0).min(p.w * 0.9);
    let mut lines = p.wrap(face, px, s, most);
    // Two lines are about as long as each other: one word alone reads as an afterthought.
    let mut wide = most;
    while lines.len() == 2 && p.width(face, px, &lines[1]) < p.width(face, px, &lines[0]) * 0.7 {
        wide -= px * 0.5;
        let l = p.wrap(face, px, s, wide);
        if l.len() != 2 {
            break;
        }
        lines = l;
    }
    p.block(&lines, face, px, p.w * 0.5, p.h * 0.93 - up, true, if old { OLD } else { WORDS }, a);
}

fn overlay(g: &Game, p: &mut Pen, unit: f32) {
    let px = (19.0 * unit).max(12.0);
    let max = p.w * 0.60;
    let lines: Vec<String> = g.overlay_lines().iter().flat_map(|l| p.wrap(Face::Regular, px, l, max)).collect();
    let w = lines.iter().map(|l| p.width(Face::Regular, px, l)).fold(0.0, f32::max);
    let lh = px * 1.25;
    p.ui.plate(8.0, 8.0, w + px, lh * lines.len() as f32 + px * 0.6, 4.0, 4.0, [0.004, 0.004, 0.006, 0.82]);
    for (i, l) in lines.iter().enumerate() {
        p.ui.text(Face::Regular, px, 8.0 + px * 0.5, 8.0 + px * 0.25 + lh * (i as f32 + 0.78), Align::Left, WORDS, l);
    }
}

fn menu(g: &mut Game, p: &mut Pen, page: &Page) {
    let rows = g.rows();
    g.sel = g.sel.min(rows.len().saturating_sub(1));
    let values = g.settings();
    let title = match page {
        Page::Title => "The Spire",
        Page::Pause => "Paused",
        Page::Settings => "Settings",
        Page::Controls => "Controls",
        Page::Journal => "Journal",
        Page::Ask { title, .. } => title.as_str(),
        _ => "This is as far as the way goes, for now",
    };
    let body = match page {
        Page::Ask { text, .. } => text.as_str(),
        Page::Journal if rows.len() == 1 => "Nothing yet. What you read is kept here.",
        Page::End if g.sim.as_ref().is_some_and(|s| s.world.name == WOOD) => "You have hold of the rail, and that is the end of the Greenwood. The floor above this one is upside down, and still only on paper.\n\nThe rest of the tower is where you left it.",
        Page::End => "You have hold of the rail, and that is the last of what has been built. The floor above this one is upside down, and still only on paper.\n\nYour game is saved, and will go on from here.",
        _ => "",
    };
    // The first page and the last stand to one side of a picture.
    let first = matches!(page, Page::Title | Page::End);
    let mut keys: Vec<(String, String)> = vec![];
    // Lines before the ones about disciplines, which stand a little apart.
    let mut plain = usize::MAX;
    // Said on one line each, unless that makes everything small: then they have a
    // column to themselves, beside the rest.
    let (asked, mut each) = (p.s, false);
    if matches!(page, Page::Controls) {
        keys.extend(CONTROLS.iter().map(|(k, what)| (g.lettered(k), what.to_string())));
        plain = keys.len();
        for a in Art::ALL.into_iter().filter(|a| g.sim.as_ref().is_some_and(|s| s.knows(*a))) {
            keys.push((a.name().into(), how(a).iter().map(|(b, what)| format!("{b}: {what}")).collect::<Vec<_>>().join(APART)));
        }
    }
    let apart = |i: usize, each: bool| if i == plain && !each { 0.5 } else { 0.0 };

    // Shrink until everything is on the screen, however large the text is set.
    let (mut px, mut head, mut shown, mut pw, mut ph, mut vw, mut lines);
    loop {
        px = 31.0 * p.s;
        head = px * match page {
            Page::Title => 3.4,
            Page::End => 1.9,
            _ => 1.55,
        };
        let lh = px * 1.42;
        let columns = if each { vec![&keys[..plain], &keys[plain..]] } else { vec![&keys[..]] };
        let mut inner = p.width(Face::Regular, head, title);
        // One width for every value, so that their arrows stand in two columns.
        vw = rows.iter().filter_map(|r| if let Act::Change(i) = r.1 { Some(p.width(Face::Regular, px, &values[i].value) + px * 0.5) } else { None }).fold(px * 5.0, f32::max);
        for (label, a) in &rows {
            let mut w = p.width(Face::Regular, px, label);
            if let Act::Change(_) = a {
                w += px * 3.4 + vw;
            }
            inner = inner.max(w);
        }
        inner = inner.max(columns.iter().map(|c| p.column(px, c)).map(|(a, b)| a + b).sum::<f32>() + (columns.len() - 1) as f32 * px * 1.6);
        let deep = columns.iter().map(|c| c.len()).max().unwrap_or(0);
        if !body.is_empty() {
            inner = inner.max((px * 17.0).min(p.w * 0.8));
        }
        lines = if body.is_empty() { vec![] } else { p.wrap(Face::Regular, px * 0.9, body, inner) };
        let fixed = px * 1.6 + head * 1.25 + lines.len() as f32 * px * 1.22 + if lines.is_empty() { 0.0 } else { px * 0.8 } + deep as f32 * px * 1.18 + if plain < keys.len() { px * apart(plain, each) } else { 0.0 } + if keys.is_empty() { 0.0 } else { px * 0.6 };
        // A long journal is shown a stretch at a time.
        shown = rows.len();
        if matches!(page, Page::Journal) {
            shown = shown.min((((p.h * 0.92 - fixed) / lh) as usize).max(4));
        }
        (pw, ph) = (inner + px * 2.4, fixed + shown as f32 * lh);
        if (pw <= p.w * 0.96 && ph <= p.h * 0.96) || p.s < 0.05 {
            break;
        }
        p.s *= 0.95;
        if !each && plain < keys.len() && p.s < asked * 0.85 {
            each = true;
            p.s = asked;
            for (name, uses) in keys.split_off(plain) {
                for (n, one) in uses.split(APART).enumerate() {
                    keys.push((if n == 0 { name.clone() } else { String::new() }, one.into()));
                }
            }
        }
    }
    let lh = px * 1.42;
    let x = if first { (p.w * 0.07).min(p.w - pw - 4.0).max(2.0) } else { (p.w - pw) * 0.5 };
    let y = if first { ((p.h - ph) * 0.62).max(2.0) } else { (p.h - ph) * 0.5 };
    if first {
        let soft = px * 4.5;
        p.ui.plate(x, y, pw, ph, px * 3.0, soft, [0.006, 0.006, 0.008, p.dark * 0.62]);
    } else {
        p.plate(x, y, pw, ph, 1.0);
    }
    let left = x + px * 1.2;
    let right = x + pw - px * 1.2;
    let mut at = y + px * 0.7 + head * 0.85;
    p.ui.text(Face::Regular, head, left, at, Align::Left, WORDS, title);
    at += head * 0.4 + px * 0.15;
    for l in &lines {
        at += px * 1.22;
        p.ui.text(Face::Regular, px * 0.9, left, at - px * 0.25, Align::Left, WORDS, l);
    }
    if !lines.is_empty() {
        at += px * 0.8;
    }
    let (mut from, top, mut low) = (left, at, at);
    let mut width = p.column(px, if each { &keys[..plain] } else { &keys[..] });
    for (i, k) in keys.iter().enumerate() {
        if each && i == plain {
            from += width.0 + width.1 + px * 1.6;
            width = p.column(px, &keys[plain..]);
            at = top;
        }
        at += px * (1.18 + apart(i, each));
        p.ui.text(Face::Regular, px * 0.86, from, at - px * 0.25, Align::Left, WARM, &k.0);
        p.ui.text(Face::Regular, px * 0.86, from + width.0, at - px * 0.25, Align::Left, WORDS, &k.1);
        low = low.max(at);
    }
    at = low;
    if !keys.is_empty() {
        at += px * 0.6;
    }
    g.beside = glam::Vec2::new((x - px * 0.6).max(1.0), p.h * 0.5);
    // Only as far as it takes to have the chosen line in view, and one beyond it.
    if std::mem::take(&mut g.follow) || g.shown != shown {
        g.top = g.top.min(g.sel.saturating_sub(1)).max((g.sel + 2).saturating_sub(shown));
    }
    g.top = g.top.min(rows.len() - shown);
    g.shown = shown;
    let start = g.top;
    for (n, (label, a)) in rows.iter().enumerate().skip(start).take(shown) {
        let on = n == g.sel;
        let r = [x, at, x + pw, at + lh];
        if on {
            p.ui.rect(x + px * 0.55, at + lh * 0.22, (px * 0.10).max(2.0), lh * 0.62, WARM);
        }
        let base = at + lh * 0.72;
        p.ui.text(Face::Regular, px, left, base, Align::Left, if on { WARM } else { WORDS }, label);
        g.hot.push((r, n, 0));
        if let Act::Change(i) = a {
            let c = if on { WARM } else { DIM };
            let v = &values[*i].value;
            p.ui.text(Face::Regular, px, right - px * 0.75 - vw * 0.5, base, Align::Center, WORDS, v);
            p.ui.text(Face::Bold, px, right, base, Align::Right, c, ">");
            p.ui.text(Face::Bold, px, right - vw - px * 1.5, base, Align::Left, c, "<");
            g.hot.push(([right - px * 1.0, r[1], r[2], r[3]], n, 1));
            g.hot.push(([right - vw - px * 2.0, r[1], right - vw - px * 0.6, r[3]], n, -1));
        }
        at += lh;
    }
    if shown < rows.len() {
        // A stretch of a long list: show which, down the side.
        let (track, all) = (shown as f32 * lh, rows.len() as f32);
        let (bx, by, bw) = (x + pw - px * 0.45, at - track, (px * 0.11).max(2.0));
        p.ui.rect(bx, by, bw, track, faded(DIM, 0.10));
        p.ui.rect(bx, by + track * start as f32 / all, bw, track * shown as f32 / all, DIM_WARM);
    }
    // The first seconds: the words are ready before the picture is.
    if matches!(page, Page::Title) && g.sim.is_none() && g.waited() {
        let px = px * 0.8;
        let w = p.width(Face::Italic, px, UNREADY);
        let base = p.h - px * 1.6;
        if base - px * 1.2 > y + ph {
            p.plate(left - px * 0.4, base - px, w + px * 0.8, px * 1.5, 1.0);
            p.ui.text(Face::Italic, px, left, base, Align::Left, DIM_WARM, UNREADY);
        }
    }
}
const APART: &str = ".  ";
const UNREADY: &str = "The valley is still being put up.";

type Lines = [(Face, String)];

/// Cut a paper into leaves of at most `per` lines, or one of `most`. A leaf ends
/// between paragraphs if that does not leave it a good deal shorter, and never
/// strands one line of a paragraph, or a scrap of the whole, on the other side.
fn cut(lines: &Lines, per: usize, most: usize) -> Vec<&Lines> {
    const FEW: usize = 5;
    let mut leaves = vec![];
    let mut rest = lines;
    if rest.len() <= most {
        return vec![rest];
    }
    let gap = |l: &(Face, String)| l.1.is_empty();
    loop {
        // Leaves never begin with a gap, nor end with one.
        rest = &rest[rest.iter().take_while(|l| gap(l)).count()..];
        if rest.len() <= per {
            leaves.push(rest);
            return leaves;
        }
        // The last cut that leaves enough for the leaf after it.
        let last = per.min(rest.len().saturating_sub(FEW)).max(1);
        let between = (1..=last).rev().find(|n| gap(&rest[*n]));
        let good = |n: &usize| {
            let before = rest[..*n].iter().rev().take_while(|l| !gap(l)).count();
            let after = rest[*n..].iter().take_while(|l| !gap(l)).count();
            before == 0 || after == 0 || (before > 1 && after > 1)
        };
        let n = between.filter(|n| n * 4 >= per * 3).or_else(|| (1..=last).rev().find(good)).unwrap_or(last);
        leaves.push(&rest[..n]);
        rest = &rest[n..];
    }
}

fn reader(g: &mut Game, p: &mut Pen, id: &str, leaf: usize) {
    let Some(d) = words::doc(id) else { return };
    let stone = d.kind == Kind::Stone;
    let px = 30.0 * p.s;
    let col = (px * if stone { 19.0 } else { 23.0 }).min(p.w * 0.84);
    let lh = px * 1.36;
    let foot = 21.0 * p.s;
    let head = px * 1.25;
    let room = p.h * 0.90 - head * 2.1 - foot * 2.6 - px;
    let per = ((room / lh) as usize).max(3);

    p.ui.old_figures = true;
    let heads = p.wrap(Face::Italic, head, d.title, col);
    let per = per.saturating_sub(((heads.len() - 1) as f32 * head * 1.2 / lh).ceil() as usize).max(2);
    let mut lines: Vec<(Face, String)> = vec![];
    for para in d.text.split("\n\n") {
        if !lines.is_empty() {
            lines.push((Face::Regular, String::new()));
        }
        let (f, t) = match para.strip_prefix('~') {
            Some(t) => (Face::Italic, t),
            None => (Face::Regular, para),
        };
        lines.extend(p.wrap(f, px, t, col).into_iter().map(|l| (f, l)));
    }
    // A line or two more than usual is better than turning over for them.
    let most = ((p.h * 0.97 - heads.len() as f32 * head * 1.2 - px * 1.6 - foot * 2.4) / lh) as usize;
    let leaves = cut(&lines, per, most.min(per + 2));
    g.leaves = leaves.len();
    let leaf = leaf.min(leaves.len() - 1);
    let tall = leaves.iter().map(|l| l.len()).max().unwrap_or(1) as f32 * lh;
    let top_h = heads.len() as f32 * head * 1.2;
    let (pw, ph) = (col + px * 2.6, tall + top_h + px * 1.6 + foot * 2.4);
    let (x, y) = ((p.w - pw) * 0.5, (p.h - ph) * 0.5);
    p.plate(x, y, pw, ph, 1.0);
    let (al, tx) = if stone { (Align::Center, p.w * 0.5) } else { (Align::Left, x + px * 1.3) };
    let mut at = y + px * 0.5;
    for l in &heads {
        at += head * 1.2;
        p.ui.text(Face::Italic, head, tx, at - head * 0.3, al, DIM_WARM, l);
    }
    at += px * 0.45;
    for (f, l) in leaves[leaf] {
        at += lh;
        p.ui.text(*f, px, tx, at - lh * 0.3, al, WORDS, l);
    }
    p.ui.old_figures = false;
    g.beside = glam::Vec2::new((x - px * 0.6).max(1.0), p.h * 0.5);
    let base = y + ph - foot * 0.85;
    let last = leaf + 1 == leaves.len();
    p.ui.text(Face::Regular, foot, x + px * 1.3, base, Align::Left, DIM_WARM, if last { "E  Close" } else { "E  Turn over" });
    if leaves.len() > 1 {
        p.ui.text(Face::Regular, foot, x + pw - px * 1.3, base, Align::Right, DIM_WARM, &format!("{} of {}", leaf + 1, leaves.len()));
    }
}
const DIM_WARM: Rgba = [0.62, 0.48, 0.32, 1.0];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every paper at many sizes: nothing is lost between two leaves, and no leaf
    /// begins or ends with a scrap.
    #[test]
    fn leaves_end_where_the_sense_does() {
        let ui = Ui::new();
        for d in words::DOCS {
            for wide in [14.0, 19.0, 23.0] {
                let mut lines: Vec<(Face, String)> = vec![];
                for para in d.text.split("\n\n") {
                    if !lines.is_empty() {
                        lines.push((Face::Regular, String::new()));
                    }
                    lines.extend(ui.wrap(Face::Regular, 30.0, para, 30.0 * wide).into_iter().map(|l| (Face::Regular, l)));
                }
                for per in [9, 12, 15, 18, 21, 26] {
                    let leaves = cut(&lines, per, per + 2);
                    let words = |l: &mut dyn Iterator<Item = &(Face, String)>| l.map(|l| l.1.as_str()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("/");
                    assert_eq!(words(&mut leaves.iter().flat_map(|l| l.iter())), words(&mut lines.iter()), "{} lost something", d.id);
                    if leaves.len() == 1 {
                        continue;
                    }
                    for (n, l) in leaves.iter().enumerate() {
                        assert!(l.len() <= per, "{}: leaf {n} is too long", d.id);
                        assert!(l.len() > 2, "{}: leaf {n} of {} is only {:?}, with {per} lines to a leaf", d.id, leaves.len(), l);
                        assert!(!l[0].1.is_empty());
                    }
                    for two in leaves.windows(2) {
                        let (a, b) = (two[0], two[1]);
                        let end = (b.as_ptr() as usize - a.as_ptr() as usize) / size_of::<(Face, String)>();
                        if end == a.len() && !a[a.len() - 1].1.is_empty() {
                            // Cut inside a paragraph: two lines at least on either side.
                            assert!(a.len() < 2 || !a[a.len() - 2].1.is_empty(), "{}: one line is left behind", d.id);
                            assert!(b.len() < 2 || !b[1].1.is_empty(), "{}: one line is carried over", d.id);
                        }
                    }
                }
            }
        }
    }
}
