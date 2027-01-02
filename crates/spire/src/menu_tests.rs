//! Pages, pressed and pointed at as a player would. Beside `game.rs`, so that
//! they can look at what is private there.

use super::*;
use crate::pages;
use spire_render::ui::Ui;

fn game(name: &str) -> Game {
    let d = std::env::temp_dir().join(format!("spire-menu-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    Game::new(Store::open(d).unwrap())
}
fn done(g: Game) {
    std::fs::remove_dir_all(&g.store.dir).unwrap();
}
fn draw(g: &mut Game, ui: &mut Ui) {
    ui.begin(g.size.0 as f32, g.size.1 as f32);
    pages::draw(g, ui);
}
fn tap(g: &mut Game, b: Btn) {
    g.press(b, false);
    g.update(DT);
    g.release(b);
    g.update(DT);
}
fn key(g: &mut Game, k: K) {
    tap(g, Btn::Key(k));
}
fn run(g: &mut Game, secs: f32) {
    for _ in 0..(secs * 60.0) as i32 {
        g.update(DT);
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
/// Point at a line by what it says and click it.
fn click(g: &mut Game, ui: &mut Ui, name: &str) {
    draw(g, ui);
    let i = g.rows().iter().position(|r| r.0 == name).unwrap_or_else(|| panic!("no \"{name}\" here, only {:?}", g.rows()));
    let r = g.hot.iter().find(|h| h.1 == i).expect("that line is not on the screen").0;
    g.point((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
    assert_eq!(g.sel, i);
    tap(g, Btn::Mouse(0));
}
/// What the window does when the mouse is let go of: see `App::place_pointer`.
fn beside(g: &mut Game) {
    g.mouse = g.beside;
    g.point(g.beside.x, g.beside.y);
}
fn at(g: &Game) -> Vec3 {
    g.sim.as_ref().unwrap().player.pos
}
/// In the test room, a moment after coming in.
fn lab(name: &str, ui: &mut Ui) -> Game {
    let mut g = game(name);
    click(&mut g, ui, "The test room");
    settle(&mut g);
    assert!(g.in_hand());
    run(&mut g, 0.3);
    g
}

#[test]
fn escape_and_then_enter_loses_nothing() {
    let mut ui = Ui::new();
    let mut g = lab("esc-enter", &mut ui);
    key(&mut g, K::F5);
    let saved = at(&g);
    g.press(Btn::Key(K::KeyW), false);
    run(&mut g, 0.7);
    g.release(Btn::Key(K::KeyW));
    run(&mut g, 0.3);
    let away = at(&g);
    assert!(away.distance(saved) > 1.0);
    for size in [(1920, 1080), (1280, 720), (640, 400), (720, 510), (3440, 1440), (3840, 2160), (1024, 1366)] {
        for text in [0.8, 1.0, 1.3, 1.6] {
            (g.size, g.set.text) = (size, text);
            for by_click in [false, true] {
                key(&mut g, K::Escape);
                draw(&mut g, &mut ui);
                beside(&mut g);
                assert_eq!(g.sel, 0, "the pointer lit another line at {size:?}, text {text}");
                tap(&mut g, if by_click { Btn::Mouse(0) } else { Btn::Key(K::Enter) });
                // A click beside the page does nothing at all.
                assert_eq!(g.in_hand(), !by_click);
                if by_click {
                    key(&mut g, K::KeyP);
                    assert!(g.in_hand(), "P does not end the pause it began");
                }
            }
        }
    }
    assert!(at(&g).distance(away) < 0.05);

    // Going back to the save asks, and the first answer is to stay.
    (g.size, g.set.text) = ((1920, 1080), 1.0);
    key(&mut g, K::Escape);
    click(&mut g, &mut ui, "Return to the last save");
    let Some(Page::Ask { text, .. }) = g.pages.last() else { panic!("it did not ask") };
    assert!(text.contains("will be lost"), "{text}");
    key(&mut g, K::Enter);
    assert!(matches!(g.pages.last(), Some(Page::Pause)));
    click(&mut g, &mut ui, "Go on");
    assert!(at(&g).distance(away) < 0.05, "staying went back");
    key(&mut g, K::Escape);
    click(&mut g, &mut ui, "Return to the last save");
    click(&mut g, &mut ui, "Return to it");
    settle(&mut g);
    assert!(g.in_hand() && at(&g).distance(saved) < 0.1, "going back did not");
    done(g);
}

#[test]
fn the_lit_line_of_the_journal_is_the_one_that_opens() {
    let mut ui = Ui::new();
    let mut g = lab("journal", &mut ui);
    let all: Vec<String> = words::DOCS.iter().take(36).map(|d| d.id.to_string()).collect();
    g.sim.as_mut().unwrap().journal = all.clone();
    for size in [(1920, 1080), (1280, 720), (3840, 2160)] {
        g.size = size;
        key(&mut g, K::KeyJ);
        draw(&mut g, &mut ui);
        assert_eq!(g.sel, 35, "it does not open on the newest paper");
        assert!(g.hot.iter().any(|h| h.1 == 35), "the newest paper is not in view");
        assert!(g.shown < 36);
        // Up and down the page, a few pixels at a time: a resting list, whatever is lit.
        for up in [false, true] {
            tap_wheel(&mut g, &mut ui, up, 40);
            let top = g.top;
            assert_eq!(top, if up { 0 } else { 37 - g.shown });
            let x = size.0 as f32 * 0.5;
            for y in (0..size.1).step_by(3) {
                g.point(x, y as f32);
                draw(&mut g, &mut ui);
                assert_eq!(g.top, top, "the list ran away from the pointer");
                if let Some((i, _)) = g.under() {
                    assert_eq!(g.sel, i);
                }
            }
        }
        // Three notches down with the pointer resting on a line: read what is lit, and come back.
        let r = g.hot[g.hot.len() / 2].0;
        g.point((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
        for _ in 0..3 {
            g.wheel(false);
            assert_eq!(g.under().map(|h| h.0), Some(g.sel));
        }
        draw(&mut g, &mut ui);
        let (lit, top) = (g.sel, g.top);
        assert!(top > 0);
        tap(&mut g, Btn::Mouse(0));
        let Some(Page::Reader { doc, .. }) = g.pages.last() else { panic!("nothing opened") };
        assert_eq!(*doc, all[lit], "another paper opened than the one that was lit");
        draw(&mut g, &mut ui);
        key(&mut g, K::Escape);
        draw(&mut g, &mut ui);
        assert_eq!((g.sel, g.top), (lit, top), "closing a paper lost the place in the journal");
        // By keys the chosen line is always in view, round both ends as well.
        for k in [K::ArrowDown, K::ArrowUp] {
            for _ in 0..40 {
                key(&mut g, k);
                draw(&mut g, &mut ui);
                assert!(g.hot.iter().any(|h| h.1 == g.sel), "line {} is out of sight", g.sel);
            }
        }
        key(&mut g, K::KeyJ);
        assert!(g.in_hand());
    }
    done(g);
}
fn tap_wheel(g: &mut Game, ui: &mut Ui, up: bool, n: usize) {
    for _ in 0..n {
        g.wheel(up);
        draw(g, ui);
    }
}

#[test]
fn a_damaged_test_room_save_leaves_the_tower_alone() {
    let mut ui = Ui::new();
    let mut g = lab("two-saves", &mut ui);
    key(&mut g, K::F5);
    key(&mut g, K::F5);
    key(&mut g, K::Escape);
    click(&mut g, &mut ui, "Save and return to the title");
    settle(&mut g);
    let (main, older) = (g.store.dir.join("save-approach.json"), g.store.dir.join("save-approach.json.before"));
    std::fs::write(&main, "the newest").unwrap();
    std::fs::write(&older, "one older").unwrap();
    std::fs::write(g.store.dir.join("save-lab.json"), "{").unwrap();
    click(&mut g, &mut ui, "The test room");
    click(&mut g, &mut ui, "Carry on from there");
    click(&mut g, &mut ui, "Use the save before it");
    settle(&mut g);
    assert!(g.in_hand());
    assert_eq!(g.sim.as_ref().unwrap().world.name, "lab");
    assert_eq!(std::fs::read_to_string(main).unwrap(), "the newest");
    assert_eq!(std::fs::read_to_string(older).unwrap(), "one older");
    done(g);
}

/// It is there to be tried, and the game one is in the middle of is not touched.
#[test]
fn the_greenwood_has_a_save_of_its_own() {
    let mut ui = Ui::new();
    let mut g = game("clearing");
    settle(&mut g);
    let main = g.store.dir.join("save-approach.json");
    std::fs::write(&main, "the tower").unwrap();
    click(&mut g, &mut ui, "The Greenwood");
    settle(&mut g);
    assert_eq!(g.sim.as_ref().unwrap().world.name, "felling");
    key(&mut g, K::F5);
    key(&mut g, K::Escape);
    click(&mut g, &mut ui, "Save and return to the title");
    settle(&mut g);
    click(&mut g, &mut ui, "The Greenwood");
    click(&mut g, &mut ui, "Carry on from there");
    settle(&mut g);
    assert!(g.in_hand());
    assert_eq!(g.sim.as_ref().unwrap().world.name, "felling");
    assert_eq!(std::fs::read_to_string(main).unwrap(), "the tower");
    done(g);
}

#[test]
fn an_older_save_is_offered_until_it_is_used() {
    let mut ui = Ui::new();
    let mut g = game("older");
    settle(&mut g);
    click(&mut g, &mut ui, "Begin");
    settle(&mut g);
    run(&mut g, 0.3);
    let there = at(&g);
    assert!(g.save(false) && g.save(false));
    key(&mut g, K::Escape);
    click(&mut g, &mut ui, "Save and return to the title");
    settle(&mut g);
    std::fs::write(g.store.dir.join("save-approach.json"), "{").unwrap();
    click(&mut g, &mut ui, "Continue");
    assert!(matches!(g.pages.last(), Some(Page::Ask { .. })));
    key(&mut g, K::Escape);
    // It is still a game to go on with, and to be asked about.
    click(&mut g, &mut ui, "Begin");
    let Some(Page::Ask { text, .. }) = g.pages.last() else { panic!("it began without asking") };
    assert!(text.contains("saved game"), "{text}");
    key(&mut g, K::Escape);
    for go_back in [true, false] {
        click(&mut g, &mut ui, "Continue");
        let Some(Page::Ask { text, .. }) = g.pages.last() else { panic!("the older save was not offered again") };
        assert!(text.contains("good order"), "{text}");
        click(&mut g, &mut ui, if go_back { "Go back" } else { "Use the save before it" });
    }
    settle(&mut g);
    assert!(g.in_hand() && at(&g).distance(there) < 0.1);
    done(g);
}

#[test]
fn the_key_that_closes_a_letter_does_not_walk() {
    let mut ui = Ui::new();
    let mut g = lab("sidestep", &mut ui);
    for k in [K::KeyD, K::ArrowRight, K::KeyE, K::Space] {
        g.open(Page::Reader { doc: "lab-bench", leaf: 0 });
        draw(&mut g, &mut ui);
        g.leaves = 1;
        let a = at(&g);
        g.press(Btn::Key(k), false);
        assert!(g.in_hand());
        run(&mut g, 0.4);
        assert!(at(&g).distance(a) < 0.02, "{k:?} closed the letter and then moved the reader {:.2} m", at(&g).distance(a));
        g.release(Btn::Key(k));
        run(&mut g, 0.3);
    }
    // Pressed again it is for walking.
    let a = at(&g);
    g.press(Btn::Key(K::KeyD), false);
    run(&mut g, 0.4);
    assert!(at(&g).distance(a) > 0.3);
    done(g);
}

/// What E would do is written on the screen whatever else is being said, and the
/// words never lie over each other.
#[test]
fn the_prompt_is_there_while_something_is_being_said() {
    let mut ui = Ui::new();
    let mut g = lab("prompt", &mut ui);
    g.fade = 0.0;
    for a in Art::ALL {
        g.sim.as_mut().unwrap().flags.insert(a.flag().to_string());
    }
    let w = g.sim.as_ref().unwrap().world.clone();
    let mut seen = 0;
    for t in &w.areas[0].interacts {
        // From straight in front, a little off and nearer, so that it is all over the screen.
        for turn in 0..8 {
            let q = glam::Quat::from_rotation_y(turn as f32 * 0.785);
            {
                let s = g.sim.as_mut().unwrap();
                let e = t.pos + q * Vec3::Z * 1.3;
                let up = s.player.height() - 0.14;
                s.player.pos = Vec3::new(e.x, s.player.pos.y, e.z);
                let d = t.pos - (s.player.pos + Vec3::Y * up);
                s.player.yaw = (-d.x).atan2(-d.z);
                s.player.pitch = (d.y / d.length()).asin();
                s.prev = s.player;
                s.tick(&Input::default());
                s.events.clear();
            }
            let Some((words, _)) = g.sim.as_ref().unwrap().offer() else { continue };
            seen += 1;
            for size in [(1920, 1080), (1280, 720), (800, 600), (3440, 1440)] {
                for text in [0.8, 1.0, 1.6] {
                    (g.size, g.set.text) = (size, text);
                    g.say("There is writing here. You would need a light to make it out. There is writing here. You would need a light to make it out. There is writing here.");
                    g.lines[0].age = 0.5;
                    g.hint = Some(Line { age: 1.0, ..Line::new(&lesson(Art::Gravitas, g.sim.as_ref().unwrap()), 5.0) });
                    g.show_card("The Drowned Exchange");
                    g.card.as_mut().unwrap().age = 2.0;
                    draw(&mut g, &mut ui);
                    let m: Vec<_> = ui.marks.iter().filter_map(|m| Some((m.rect, m.text.clone()?))).collect();
                    assert!(m.iter().any(|m| m.1 == spire_render::text::dressed(spire_render::text::Face::Regular, &words)), "\"{words}\" is not offered at {size:?}, text {text}");
                    for (i, a) in m.iter().enumerate() {
                        assert!(a.0[0] >= 0.0 && a.0[1] >= 0.0 && a.0[2] <= size.0 as f32 && a.0[3] <= size.1 as f32, "\"{}\" runs off {size:?}, text {text}", a.1);
                        for b in &m[i + 1..] {
                            let over = (a.0[2].min(b.0[2]) - a.0[0].max(b.0[0])).min(a.0[3].min(b.0[3]) - a.0[1].max(b.0[1]));
                            assert!(over < 1.5, "\"{}\" lies over \"{}\" by {over:.1} at {size:?}, text {text}", a.1, b.1);
                        }
                    }
                    // Straight after an answer the next question waits a moment.
                    g.lines[0].answer = true;
                    draw(&mut g, &mut ui);
                    assert!(!ui.marks.iter().any(|m| m.text.as_deref() == Some("E")));
                    g.lines[0].age = 1.6;
                    draw(&mut g, &mut ui);
                    assert!(ui.marks.iter().any(|m| m.text.as_deref() == Some("E")));
                }
            }
        }
    }
    assert!(seen > 5, "only {seen} prompts were tried");
    done(g);
}

/// Setting off at once, every hint stays long enough to read, and one about a
/// discipline is not pushed aside by one about carrying things.
#[test]
fn hints_can_be_read() {
    let mut ui = Ui::new();
    let mut g = game("hints");
    settle(&mut g);
    click(&mut g, &mut ui, "Begin");
    settle(&mut g);
    g.press(Btn::Key(K::KeyW), false);
    g.press(Btn::Key(K::ShiftLeft), false);
    let mut stayed: Vec<(String, f32)> = vec![];
    for _ in 0..60 * 24 {
        g.update(DT);
        let Some(h) = &g.hint else { continue };
        if stayed.last().is_none_or(|l| l.0 != h.text) {
            stayed.push((h.text.clone(), 0.0));
        }
        stayed.last_mut().unwrap().1 += DT;
    }
    assert!(stayed.len() >= 3, "{stayed:?}");
    assert!(stayed[0].0.contains("arrow keys") && stayed[1].0.contains("Shift to run"));
    for (t, up) in &stayed[..stayed.len() - 1] {
        assert!(*up > 4.9, "\"{t}\" was up for {up:.1} s");
    }

    // The rest of what is taught, by the discipline that is learned.
    let s = g.sim.as_mut().unwrap();
    let one = lesson(Art::Ignis, s);
    assert!(one.contains("ember") && !one.contains("change"), "{one}");
    s.flags.insert(Art::Ignis.flag().into());
    s.flags.insert(Art::Manus.flag().into());
    let two = lesson(Art::Manus, s);
    assert!(two.contains("Wheel: nearer") && two.contains("1, 2 or Q"), "{two}");
    done(g);
}

#[test]
fn controls_say_what_each_discipline_does_once_it_is_known() {
    let mut ui = Ui::new();
    let mut g = lab("controls", &mut ui);
    let said = |g: &mut Game, ui: &mut Ui| {
        key(g, K::Escape);
        click(g, ui, "Controls");
        draw(g, ui);
        let all: Vec<String> = ui.marks.iter().filter_map(|m| m.text.clone()).collect();
        click(g, ui, "Done");
        // Back on the line that opened it.
        assert_eq!(g.rows()[g.sel].0, "Controls");
        key(g, K::Escape);
        all.join("/")
    };
    for a in Art::ALL {
        g.sim.as_mut().unwrap().flags.remove(a.flag());
    }
    for (n, a) in Art::ALL.into_iter().enumerate() {
        let before = said(&mut g, &mut ui);
        assert!(!Art::ALL[n..].iter().any(|a| before.contains(a.name())), "it gives away what has not been learned: {before}");
        g.sim.as_mut().unwrap().flags.insert(a.flag().into());
        let after = said(&mut g, &mut ui);
        assert!(after.contains(a.name()) && after.contains(how(a)[0].1) && after.contains(how(a)[1].1), "{after}");
    }
    done(g);
}

#[test]
fn settings_are_kept_and_quick_to_set() {
    let mut ui = Ui::new();
    let mut g = game("settings");
    settle(&mut g);
    // The whole width of the mouse's setting, by the arrow, held down.
    click(&mut g, &mut ui, "Settings");
    draw(&mut g, &mut ui);
    let (r, i, _) = *g.hot.iter().find(|h| h.1 == 6 && h.2 == 1).unwrap();
    assert_eq!(g.settings()[i].name, "Mouse sensitivity");
    g.point((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
    g.press(Btn::Mouse(0), false);
    assert_eq!(g.set.mouse, 1.1);
    let mut secs = 0.0;
    while g.set.mouse < 4.0 {
        g.update(DT);
        draw(&mut g, &mut ui);
        secs += DT;
        assert!(secs < 3.0, "only at {} after {secs:.1} s", g.set.mouse);
    }
    g.release(Btn::Mouse(0));
    for (up, down) in [(4.0, 3.75), (2.0, 1.9), (1.0, 0.95)] {
        g.set.mouse = up;
        g.change(6, -1, false);
        assert!((g.set.mouse - down).abs() < 1e-4, "{up} went down to {}", g.set.mouse);
        g.change(6, 1, false);
        assert!((g.set.mouse - up).abs() < 1e-4, "and back up to {}", g.set.mouse);
    }
    // The window is closed with the page still open.
    g.keep_settings();
    let Found::Good(kept) = g.store.settings() else { panic!() };
    assert_eq!(kept, g.set);
    // The view behind the page goes to the one being set, and comes back.
    run(&mut g, 2.0);
    assert!((g.frame().unwrap().cam.fov - g.fov()).abs() < 0.001);
    key(&mut g, K::Escape);
    run(&mut g, 2.0);
    assert!((g.frame().unwrap().cam.fov - TITLE_VIEW).abs() < 0.001);

    // F11 goes back to the kind of full screen that was chosen.
    for kind in [Display::Fullscreen, Display::Borderless] {
        g.set.display = kind;
        key(&mut g, K::F11);
        assert_eq!(g.set.display, Display::Windowed);
        key(&mut g, K::F11);
        assert_eq!(g.set.display, kind);
    }

    // Surfaces are chosen at the start, and the page says so while they differ.
    g.coarse = true;
    g.set.quality = 0;
    g.change(3, 1, false);
    assert!(g.toasts.iter().any(|t| t.text.contains("sharper")));
    g.change(3, -1, false);
    assert!(!g.toasts.iter().any(|t| t.text.contains("sharper")));
    done(g);
}

#[test]
fn a_new_letter_rustles_once() {
    let mut ui = Ui::new();
    let mut g = lab("rustle", &mut ui);
    let w = g.sim.as_ref().unwrap().world.clone();
    let t = w.areas[0].interacts.iter().find(|t| matches!(t.verb, spire_sim::level::Verb::Read("lab-bench"))).unwrap();
    // Stand before it and press E, from whichever side it can be reached.
    for turn in 0..8 {
        let s = g.sim.as_mut().unwrap();
        let e = t.pos + glam::Quat::from_rotation_y(turn as f32 * 0.785) * Vec3::Z * 1.2;
        s.player.pos = Vec3::new(e.x, s.player.pos.y, e.z);
        let d = t.pos - s.player.eye();
        s.player.yaw = (-d.x).atan2(-d.z);
        s.player.pitch = (d.y / d.length()).asin();
        s.prev = s.player;
        g.update(DT);
        g.sounds.clear();
        key(&mut g, K::KeyE);
        if matches!(g.pages.last(), Some(Page::Reader { .. })) {
            break;
        }
    }
    assert!(matches!(g.pages.last(), Some(Page::Reader { .. })), "it could not be read");
    let n = g.sounds.iter().filter(|m| matches!(m, Msg::Play(Cue::Page, _))).count();
    assert_eq!(n, 1);
    assert!(g.toasts.iter().any(|t| t.text == "Kept in your journal"));
    done(g);
}

#[test]
fn a_french_keyboard_is_told_its_own_letters() {
    let mut g = game("azerty");
    g.hint = Some(Line::new("W A S D or the arrow keys to walk, the mouse to look", 5.0));
    // Told W, the player presses the key with W on it, which is where Z is on others.
    g.typed(K::KeyZ, 'w');
    assert!(g.hint.as_ref().unwrap().text.starts_with("Z Q S D or the arrow"));
    assert_eq!(g.lettered("1 to 4, Q or wheel"), "1 to 4, A or wheel");
    assert_eq!(g.lettered("1, 2 or Q: change discipline"), "1, 2 or A: change discipline");
    g.typed(K::KeyW, 'W');
    assert!(g.hint.as_ref().unwrap().text.starts_with("W A S D"));
    assert_eq!(g.lettered("1 to 4, Q or wheel"), "1 to 4, Q or wheel");
    done(g);
}

/// Going round with Q shows each discipline's reminder for a moment. That is not
/// having read it, and it is there again the next time.
#[test]
fn a_reminder_gone_past_is_not_used_up() {
    let mut ui = Ui::new();
    let mut g = lab("reminder", &mut ui);
    for a in Art::ALL {
        g.sim.as_mut().unwrap().flags.insert(a.flag().into());
    }
    g.told = [false; 4];
    (g.hint, g.reminding) = (None, None);
    let shown = |g: &Game, a: Art| g.hint.as_ref().is_some_and(|h| h.text.contains(how(a)[0].1));
    for _ in 0..8 {
        key(&mut g, K::KeyQ);
        run(&mut g, 0.2);
    }
    for (k, a) in [(K::Digit1, Art::Ignis), (K::Digit2, Art::Manus), (K::Digit3, Art::Vox), (K::Digit4, Art::Gravitas)] {
        if g.sim.as_ref().unwrap().chosen != Some(a) {
            key(&mut g, k);
        }
        assert!(shown(&g, a), "nothing about {}: {:?}", a.name(), g.hint.as_ref().map(|h| &h.text));
        run(&mut g, 4.0);
    }
    // Now they have been read, and are not said again; nor is one of them left
    // up over the wrong discipline.
    for (k, a) in [(K::Digit1, Art::Ignis), (K::Digit2, Art::Manus)] {
        key(&mut g, k);
        assert!(Art::ALL.iter().all(|a| !shown(&g, *a)), "{} was explained twice", a.name());
        run(&mut g, 0.5);
    }
    done(g);
}

/// Text size is changed by the person who needs it larger, with the page growing
/// at every click: the arrow stays under the pointer until the pointer moves.
#[test]
fn text_can_be_made_larger_without_touching_the_volume() {
    let mut ui = Ui::new();
    let mut g = game("text");
    settle(&mut g);
    for size in [(1280, 720), (1920, 1080), (3840, 2160)] {
        g.size = size;
        (g.set.text, g.set.volume) = (0.8, 0.8);
        click(&mut g, &mut ui, "Settings");
        draw(&mut g, &mut ui);
        let (r, i, _) = *g.hot.iter().find(|h| h.1 == 9 && h.2 == 1).unwrap();
        assert_eq!(g.settings()[i].name, "Text size");
        g.point((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
        for _ in 0..12 {
            tap(&mut g, Btn::Mouse(0));
            draw(&mut g, &mut ui);
        }
        assert_eq!((g.set.text, g.set.volume), (1.6, 0.8), "at {size:?}");
        let small = g.hot[0].0;
        g.point(2.0, 2.0);
        draw(&mut g, &mut ui);
        assert!(g.hot[0].0[3] - g.hot[0].0[1] > (small[3] - small[1]) * 1.05, "the page never took the new size");
        key(&mut g, K::Escape);
    }
    done(g);
}

/// At the largest text, what the disciplines do is on lines of its own sooner
/// than small.
#[test]
fn large_text_is_large_on_the_controls_page() {
    let mut ui = Ui::new();
    let mut g = lab("large", &mut ui);
    for a in Art::ALL {
        g.sim.as_mut().unwrap().flags.insert(a.flag().into());
    }
    g.size = (1920, 1080);
    // With SPIRE_TOUR=folder it also takes a picture of each.
    let dir = std::env::var_os("SPIRE_TOUR").map(std::path::PathBuf::from);
    let mut tall = |g: &mut Game, text: f32| {
        g.set.text = text;
        key(g, K::Escape);
        click(g, &mut ui, "Controls");
        draw(g, &mut ui);
        let row = ui.marks.iter().find(|m| m.text.as_deref().is_some_and(|t| t.contains(how(Art::Vox)[0].1))).unwrap().rect;
        assert!(ui.marks.iter().all(|m| m.rect[0] >= 0.0 && m.rect[1] >= 0.0 && m.rect[2] <= 1920.0 && m.rect[3] <= 1080.0));
        if let Some(d) = &dir {
            let mut r = crate::shot::renderer(spire_render::Quality::level(0)).unwrap();
            r.set_world(&g.sim.as_ref().unwrap().world);
            r.ui.begin(1920.0, 1080.0);
            pages::draw(g, &mut r.ui);
            let px = r.snapshot(1920, 1080, g.frame().as_ref());
            std::fs::create_dir_all(d).unwrap();
            crate::shot::save_png(&d.join(format!("controls-{text}.png")), 1920, 1080, &px).unwrap();
        }
        key(g, K::Escape);
        key(g, K::Escape);
        row[3] - row[1]
    };
    let (usual, large) = (tall(&mut g, 1.0), tall(&mut g, 1.6));
    println!("{usual} and {large}");
    assert!(large > usual * 1.2, "{large} is hardly larger than {usual}");
    done(g);
}

/// "Go back" from a question is a way back to the line that was lit, not to the
/// first one, from where a careless Up and Enter leaves the game.
#[test]
fn going_back_from_a_question_is_going_back() {
    let mut ui = Ui::new();
    let mut g = lab("question", &mut ui);
    g.save(false);
    key(&mut g, K::Escape);
    click(&mut g, &mut ui, "Save and return to the title");
    settle(&mut g);
    click(&mut g, &mut ui, "The test room");
    assert!(matches!(g.pages.last(), Some(Page::Ask { .. })), "{:?}", g.pages);
    click(&mut g, &mut ui, "Go back");
    assert_eq!(g.rows()[g.sel].0, "The test room");
    done(g);
}
