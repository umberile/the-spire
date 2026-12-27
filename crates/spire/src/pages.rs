//! How the pages look: words on soft dark plates, and nothing else.

use crate::game::{Act, Game, Page};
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

const CONTROLS: &[(&str, &str)] = &[
    ("W A S D", "Walk"),
    ("Mouse", "Look"),
    ("Shift", "Run"),
    ("Space", "Jump"),
    ("Ctrl or C", "Crouch"),
    ("E", "Read, pick up, put down, light, ring"),
    ("Left button", "Use the discipline in hand, once you have one"),
    ("Right button or F", "Its second use, or throw what you carry"),
    ("1 to 4, Q or wheel", "Choose a discipline"),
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
        self.ui.fonts.wrap(f, px, s, max)
    }
    fn width(&self, f: Face, px: f32, s: &str) -> f32 {
        self.ui.fonts.width(f, px, s)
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
}

/// In at the start, out at the end.
fn ease(age: f32, left: f32) -> f32 {
    (age / 0.35).min(left / 0.7).clamp(0.0, 1.0)
}

pub fn draw(g: &mut Game, ui: &mut Ui) {
    let (w, h) = (g.size.0 as f32, g.size.1 as f32);
    let unit = (h / 1080.0).min(w / 1500.0).max(0.5);
    let mut p = Pen { ui, w, h, s: unit * g.set.text, dark: g.set.plates, busy: vec![] };
    g.hot.clear();
    match g.pages.last().cloned() {
        None => hud(g, &mut p),
        Some(Page::Reader { doc, leaf }) => reader(g, &mut p, doc, leaf),
        Some(Page::Loading) => {
            let px = 30.0 * p.s;
            let (x, y) = (p.w * 0.5, p.h * 0.5);
            p.block(&["Building the place...".into()], Face::Regular, px, x, y, false, WORDS, 1.0);
        }
        Some(page) => menu(g, &mut p, &page),
    }
    toasts(g, &mut p);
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
    disciplines(g, s, p);
    if let Some(c) = &g.card {
        let px = 62.0 * p.s;
        let a = ((c.age - 0.8) / 1.2).min(c.left / 1.6).clamp(0.0, 1.0);
        let w = p.width(Face::Regular, px, &c.text);
        p.plate(p.w * 0.5 - w * 0.5 - px * 0.6, p.h * 0.24 - px, w + px * 1.2, px * 1.5, a * 0.7);
        p.ui.text(Face::Regular, px, p.w * 0.5, p.h * 0.24, Align::Center, faded(WORDS, a), &c.text);
    }

    if let Some((words, at)) = s.offer().filter(|_| g.lines.is_empty()) {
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
            p.plate(left, top, pw, px * 1.7, 1.0);
            p.ui.text(Face::Bold, px, left + px * 0.6, top + px * 1.13, Align::Left, WARM, "E");
            p.ui.text(Face::Regular, px, left + px * 0.6 + kw, top + px * 1.13, Align::Left, WORDS, &words);
        }
    }
}

/// What you know, in the corner, and which of it is in hand.
fn disciplines(g: &Game, s: &Sim, p: &mut Pen) {
    let mine: Vec<Art> = Art::ALL.into_iter().filter(|a| s.knows(*a)).collect();
    if mine.is_empty() {
        return;
    }
    // Plain for a moment after a change, and then out of the way.
    let a = 0.42 + 0.58 * (1.0 - (g.fresh - 2.5) / 1.5).clamp(0.0, 1.0);
    let px = 25.0 * p.s;
    let gap = px * 0.9;
    let word = |p: &Pen, a: Art| (p.width(Face::Bold, px * 0.72, "3") + px * 0.28, p.width(Face::Regular, px, a.name()));
    let w: f32 = mine.iter().map(|a| word(p, *a)).map(|(k, n)| k + n).sum::<f32>() + gap * (mine.len() - 1) as f32;
    let (x, mut y) = (p.w * 0.98 - w - px * 1.2, p.h * 0.965 - px * 1.5);
    // Above whatever is being said there.
    for _ in 0..3 {
        for b in &p.busy {
            if b[2] > x - px * 0.4 && b[3] > y && b[1] < y + px * 1.5 {
                y = b[1] - px * 1.8;
            }
        }
    }
    p.plate(x, y, w + px * 1.2, px * 1.5, a);
    let mut at = x + px * 0.6;
    for m in mine {
        let on = s.chosen == Some(m);
        let (k, n) = word(p, m);
        p.ui.text(Face::Bold, px * 0.72, at, y + px * 1.02, Align::Left, faded(if on { WARM } else { DIM }, a), ["1", "2", "3", "4"][m as usize]);
        p.ui.text(Face::Regular, px, at + k, y + px * 1.02, Align::Left, faded(if on { WORDS } else { DIM }, a), m.name());
        at += k + n + gap;
    }
}

fn subtitle(p: &mut Pen, s: &str, old: bool, a: f32, up: f32) {
    let px = 31.0 * p.s;
    let face = if old { Face::Italic } else { Face::Regular };
    let lines = p.wrap(face, px, s, (p.w * 0.62).max(px * 12.0).min(p.w * 0.9));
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
        Page::End => "The gate is chained, and so far the street behind it is only something to look at. The Drowned Exchange has not been built yet, and neither has the rest of the tower.",
        _ => "",
    };
    let first = matches!(page, Page::Title);
    let keys: &[(&str, &str)] = if matches!(page, Page::Controls) { CONTROLS } else { &[] };

    // Shrink until everything is on the screen, however large the text is set.
    let (mut px, mut head, mut shown, mut pw, mut ph, mut lines);
    loop {
        px = 31.0 * p.s;
        head = px * if first { 3.4 } else { 1.55 };
        let lh = px * 1.42;
        let key_w = keys.iter().map(|k| p.width(Face::Bold, px * 0.86, k.0)).fold(0.0, f32::max) + px;
        let mut inner = p.width(Face::Regular, head, title);
        for (label, a) in &rows {
            let mut w = p.width(Face::Regular, px, label);
            if let Act::Change(i) = a {
                w += px * 3.4 + p.width(Face::Regular, px, &values[*i].value).max(px * 5.0);
            }
            inner = inner.max(w);
        }
        for k in keys {
            inner = inner.max(key_w + p.width(Face::Regular, px * 0.86, k.1));
        }
        if !body.is_empty() {
            inner = inner.max((px * 17.0).min(p.w * 0.8));
        }
        lines = if body.is_empty() { vec![] } else { p.wrap(Face::Regular, px * 0.9, body, inner) };
        let fixed = px * 1.6 + head * 1.25 + lines.len() as f32 * px * 1.22 + if lines.is_empty() { 0.0 } else { px * 0.8 } + keys.len() as f32 * px * 1.18 + if keys.is_empty() { 0.0 } else { px * 0.6 };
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
    let key_w = keys.iter().map(|k| p.width(Face::Bold, px * 0.86, k.0)).fold(0.0, f32::max) + px;
    for k in keys {
        at += px * 1.18;
        p.ui.text(Face::Bold, px * 0.86, left, at - px * 0.25, Align::Left, WARM, k.0);
        p.ui.text(Face::Regular, px * 0.86, left + key_w, at - px * 0.25, Align::Left, WORDS, k.1);
    }
    if !keys.is_empty() {
        at += px * 0.6;
    }
    let start = (g.sel + 1).saturating_sub(shown.div_ceil(2)).min(rows.len() - shown);
    for (n, (label, a)) in rows.iter().enumerate().skip(start).take(shown) {
        let on = n == g.sel;
        let r = [x, at, x + pw, at + lh];
        if on {
            p.ui.rect(x + px * 0.55, at + lh * 0.22, (px * 0.10).max(2.0), lh * 0.62, WARM);
        }
        let base = at + lh * 0.72;
        p.ui.text(Face::Regular, px, left, base, Align::Left, if on { WARM } else { WORDS }, label);
        // A stretch of a long list: say that it goes on.
        if shown < rows.len() && ((n == start && start > 0) || (n == start + shown - 1 && n + 1 < rows.len())) {
            p.ui.text(Face::Regular, px, right + px * 0.9, base, Align::Right, DIM, "...");
        }
        g.hot.push((r, n, 0));
        if let Act::Change(i) = a {
            let c = if on { WARM } else { DIM };
            let v = &values[*i].value;
            let vw = p.width(Face::Regular, px, v).max(px * 5.0);
            p.ui.text(Face::Regular, px, right - px * 0.75 - vw * 0.5, base, Align::Center, WORDS, v);
            p.ui.text(Face::Bold, px, right, base, Align::Right, c, ">");
            p.ui.text(Face::Bold, px, right - vw - px * 1.5, base, Align::Left, c, "<");
            g.hot.push(([right - px * 1.0, r[1], r[2], r[3]], n, 1));
            g.hot.push(([right - vw - px * 2.0, r[1], right - vw - px * 0.6, r[3]], n, -1));
        }
        at += lh;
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
    // Leaves never begin with a gap.
    let mut leaves: Vec<&[(Face, String)]> = vec![];
    let mut rest = &lines[..];
    while !rest.is_empty() {
        while rest.first().is_some_and(|l| l.1.is_empty()) {
            rest = &rest[1..];
        }
        let n = per.min(rest.len());
        leaves.push(&rest[..n]);
        rest = &rest[n..];
    }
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
    let base = y + ph - foot * 0.85;
    let last = leaf + 1 == leaves.len();
    p.ui.text(Face::Regular, foot, x + px * 1.3, base, Align::Left, DIM_WARM, if last { "E  Close" } else { "E  Turn over" });
    if leaves.len() > 1 {
        p.ui.text(Face::Regular, foot, x + pw - px * 1.3, base, Align::Right, DIM_WARM, &format!("{} of {}", leaf + 1, leaves.len()));
    }
}
const DIM_WARM: Rgba = [0.62, 0.48, 0.32, 1.0];
