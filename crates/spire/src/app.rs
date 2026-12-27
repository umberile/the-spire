//! The window, the graphics card, the keys and the clock.

use crate::game::{Btn, Game, Want};
use crate::sitting::{Frame, Sitting};
use crate::sound::Speakers;
use crate::store::{Display, Store};
use crate::{oops, pages, shot};
use spire_render::{gpu, wgpu, Quality, Renderer};
use spire_sim::world::World;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::monitor::MonitorHandle;
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

struct Screen {
    surface: wgpu::Surface<'static>,
    cfg: wgpu::SurfaceConfiguration,
    r: Renderer,
    /// The world the card has been given.
    given: Option<Arc<World>>,
    lost: Arc<AtomicBool>,
    /// Frames the card has been asked for and may not have finished, oldest first.
    asked: VecDeque<wgpu::SubmissionIndex>,
}

impl Screen {
    /// Is the card ready for another frame? Never more than two are left unfinished.
    ///
    /// The library means to see to this itself, but on DirectX 12 it stops waiting after a
    /// second and queues another frame regardless. A card slower than that would fall further
    /// and further behind the player's hands. Waiting here in short turns also keeps the
    /// world and the controls going while a slow card catches up.
    fn ready(&mut self) -> bool {
        while self.asked.len() >= 2 {
            let oldest = wgpu::PollType::Wait { submission_index: self.asked.front().cloned(), timeout: Some(Duration::from_millis(50)) };
            match self.r.gpu.device.poll(oldest) {
                Err(wgpu::PollError::Timeout) => return false,
                Err(e) => log::warn!("waiting for the card: {e}"),
                Ok(_) => {}
            }
            self.asked.pop_front();
        }
        true
    }
}

pub struct App {
    game: Game,
    window: Option<Arc<Window>>,
    screen: Option<Screen>,
    ears: Speakers,
    /// How this sitting is running, for the player to send back.
    sitting: Option<Sitting>,
    /// The settings it last heard of.
    told: String,
    began: Instant,
    last: Instant,
    /// When the last picture was begun.
    drawn: Instant,
    shown: bool,
    focused: bool,
    hidden: bool,
    grabbed: bool,
    alt: bool,
    /// The mouse was let go of for a page, which has still to be drawn.
    put_pointer: bool,
    picture: bool,
    rebuilt: u32,
    failed: bool,
    windowed: (PhysicalSize<u32>, Option<PhysicalPosition<i32>>),
}

/// Ways of reaching the graphics card, best first: every real card by every way,
/// and only then drawing in software.
pub fn ways() -> Vec<(wgpu::Backends, bool)> {
    let ask = std::env::args().find_map(|a| a.strip_prefix("--graphics=").map(str::to_lowercase));
    let order: &[wgpu::Backends] = match ask.as_deref() {
        Some("dx12") => &[wgpu::Backends::DX12],
        Some("vulkan") => &[wgpu::Backends::VULKAN],
        _ => &[wgpu::Backends::VULKAN, wgpu::Backends::DX12],
    };
    let here = wgpu::Instance::enabled_backend_features();
    [false, true].iter().flat_map(|soft| order.iter().filter(|b| here.contains(**b)).map(|b| (*b, *soft))).collect()
}

fn screen(w: &Arc<Window>, q: Quality, vsync: bool) -> Result<Screen, String> {
    let mut why = String::from("No graphics card was found.");
    for (b, soft) in ways() {
        let inst = gpu::instance(b);
        let made = inst.create_surface(w.clone()).map_err(|e| e.to_string()).and_then(|s| Ok((gpu::Gpu::new(inst, b, Some(&s), soft)?, s)));
        let (g, surface) = match made {
            Ok(v) => v,
            Err(e) => {
                log::info!("{b:?}{}: {e}", if soft { " in software" } else { "" });
                if !e.starts_with("No graphics card") {
                    why = e;
                }
                continue;
            }
        };
        let caps = surface.get_capabilities(&g.adapter);
        let size = w.inner_size();
        let Some(mut cfg) = surface.get_default_config(&g.adapter, size.width.max(1), size.height.max(1)) else {
            why = format!("\"{}\" cannot draw to this window.", g.info.name);
            log::warn!("{b:?}: {why}");
            continue;
        };
        let Some(fmt) = caps.formats.iter().copied().find(|f| matches!(f, wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb)) else {
            why = format!("\"{}\" offers no ordinary colour format.", g.info.name);
            log::warn!("{b:?}: {why}, only {:?}", caps.formats);
            continue;
        };
        cfg.format = fmt;
        cfg.present_mode = present(vsync);
        cfg.desired_maximum_frame_latency = 2;
        surface.configure(&g.device, &cfg);
        let lost = Arc::new(AtomicBool::new(false));
        let l = lost.clone();
        g.device.set_device_lost_callback(move |r, m| {
            log::error!("graphics card lost: {r:?} {m}");
            l.store(true, Ordering::Relaxed);
        });
        let n = AtomicU32::new(0);
        g.device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            // The same complaint every frame would fill the disk.
            if n.fetch_add(1, Ordering::Relaxed) < 20 {
                log::error!("graphics: {e}");
            }
        }));
        log::info!("graphics: {} ({:?}), {} {}, {:?}", g.info.name, g.info.backend, g.info.driver, g.info.driver_info, fmt);
        return Ok(Screen { surface, cfg, r: Renderer::new(g, fmt, q), given: None, lost, asked: VecDeque::new() });
    }
    Err(format!("The game could not start the graphics card.\n\n{why}\n\nInstalling the newest driver for your graphics card usually puts this right."))
}

fn present(vsync: bool) -> wgpu::PresentMode {
    if vsync { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync }
}

impl App {
    fn monitor(&self, el: &ActiveEventLoop) -> Option<MonitorHandle> {
        el.available_monitors().nth(self.game.set.monitor).or_else(|| el.primary_monitor()).or_else(|| el.available_monitors().next())
    }

    fn fullscreen(&self, el: &ActiveEventLoop) -> Option<Fullscreen> {
        let m = self.monitor(el);
        match self.game.set.display {
            Display::Windowed => None,
            Display::Borderless => Some(Fullscreen::Borderless(m)),
            Display::Fullscreen => {
                // The screen's own size, as fast as it will go.
                let best = m.as_ref().and_then(|m| m.video_modes().filter(|v| v.size() == m.size()).max_by_key(|v| (v.bit_depth(), v.refresh_rate_millihertz())));
                Some(match best {
                    Some(v) => Fullscreen::Exclusive(v),
                    None => Fullscreen::Borderless(m),
                })
            }
        }
    }

    fn apply_display(&mut self, el: &ActiveEventLoop) {
        let Some(w) = self.window.clone() else { return };
        let full = self.fullscreen(el);
        log::info!("display: {:?} on screen {}", self.game.set.display, self.game.set.monitor);
        let windowed = full.is_none();
        w.set_fullscreen(full);
        if windowed {
            let _ = w.request_inner_size(self.windowed.0);
            if let Some(m) = self.monitor(el) {
                // In the middle of the chosen screen, wherever it was before.
                let (p, s, z) = (m.position(), m.size(), self.windowed.0);
                let at = |p: i32, s: u32, z: u32| p + (s as i32 - z as i32).max(60) / 2;
                w.set_outer_position(self.windowed.1.unwrap_or(PhysicalPosition::new(at(p.x, s.width, z.width), at(p.y, s.height, z.height))));
            }
        }
        // Changing screens can drop the grip on the mouse.
        self.grabbed = false;
    }

    /// Hold the mouse while playing; let go the moment anything else is happening.
    fn mind_mouse(&mut self) {
        let Some(w) = &self.window else { return };
        let want = self.focused && self.game.in_hand();
        if want == self.grabbed {
            return;
        }
        if want {
            let held = w.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined));
            if let Err(e) = held {
                log::warn!("the mouse cannot be held: {e}");
            }
            w.set_cursor_visible(false);
        } else {
            let _ = w.set_cursor_grab(CursorGrabMode::None);
            w.set_cursor_visible(true);
            self.put_pointer = self.focused;
        }
        self.grabbed = want;
    }

    /// Leave the pointer next to the page that has just been drawn, and on no line of
    /// it: a hand that goes from the mouse to Enter must not find another line lit
    /// than the first.
    fn place_pointer(&mut self) {
        if let (Some(w), true) = (&self.window, std::mem::take(&mut self.put_pointer) && !self.grabbed) {
            let at = self.game.beside;
            if let Err(e) = w.set_cursor_position(PhysicalPosition::new(at.x as f64, at.y as f64)) {
                log::info!("the pointer stays where it is: {e}");
            }
            // Either way a click means nothing before the mouse has moved.
            self.game.mouse = at;
        }
    }

    /// Out of sight first: putting everything away can take a second.
    fn leave(&mut self, el: &ActiveEventLoop) {
        self.game.keep_settings();
        if let Some(w) = &self.window {
            let _ = w.set_cursor_grab(CursorGrabMode::None);
            w.set_visible(false);
        }
        el.exit();
    }

    fn build_screen(&mut self, el: &ActiveEventLoop) {
        let Some(w) = self.window.clone() else { return };
        self.screen = None;
        let t = Instant::now();
        match screen(&w, Quality::level(self.game.set.quality.into()), self.game.set.vsync) {
            Ok(mut s) => {
                log::info!("drawing ready in {:.2} s", t.elapsed().as_secs_f32());
                // A card that shares the processor's memory begins at Medium, until somebody says otherwise.
                if s.r.gpu.info.device_type == wgpu::DeviceType::IntegratedGpu && self.game.set.quality > 1 && !self.game.store.dir.join("settings.json").exists() {
                    self.game.set.quality = 1;
                    s.r.set_quality(Quality::level(1));
                }
                let i = &s.r.gpu.info;
                self.game.about = format!("{}, {:?}, {} {}", i.name, i.backend, i.driver, i.driver_info);
                self.screen = Some(s);
                self.game.coarse = self.game.set.quality == 0;
            }
            Err(e) => {
                oops::tell("The Spire could not start", &e);
                self.failed = true;
                el.exit();
            }
        }
    }

    fn report(&mut self) {
        let g = &self.game;
        let (avg, mid, slow) = g.pace();
        let worst = g.frames.iter().copied().fold(0.0, f32::max);
        let over = g.frames.iter().filter(|f| **f > 17.5).count();
        let s = &g.set;
        let mut t = format!("The Spire {}, {} {}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS, if cfg!(debug_assertions) { "(debug)" } else { "" });
        t += &format!("Card: {}\nSound: {}\n", g.about, self.ears.about);
        t += &format!("Size: {} x {}, {:?}, quality {}, vsync {}, field of view {}\n", g.size.0, g.size.1, s.display, s.quality, s.vsync, s.fov);
        t += &format!("Last {} frames: average {avg:.2} ms, middle {mid:.2}, slowest hundredth {slow:.2}, worst {worst:.2}, {over} over 17.5\n", g.frames.len());
        for l in g.overlay_lines() {
            t += &format!("  {l}\n");
        }
        if let Some(sim) = &g.sim {
            t += &format!("Up {:.2}, speed {:.2}, on the ground: {}, carrying: {}\n", sim.player.up(), sim.player.vel.length(), sim.player.grounded, sim.held.is_some());
            t += &format!("Marks: {}\n", sim.flags.iter().cloned().collect::<Vec<_>>().join(", "));
        }
        t += "Log:\n";
        t += &oops::tail(30, &g.store.dir);
        let when = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let p = g.store.dir.join("reports").join(format!("report-{when}.txt"));
        let kept = std::fs::write(&p, &t);
        let copied = oops::to_clipboard(&t);
        let say = match (kept, copied) {
            (Ok(()), true) => "Report saved, and copied ready to paste",
            (Ok(()), false) => "Report saved in the reports folder",
            (Err(_), true) => "Report copied ready to paste",
            (Err(e), false) => {
                log::error!("report not saved: {e}");
                "The report could not be saved"
            }
        };
        log::info!("{say}");
        self.game.toast(say);
        if let Some(l) = &mut self.sitting {
            l.just("an F4 report");
        }
    }

    fn take_picture(&mut self) {
        let (Some(s), (w, h)) = (&mut self.screen, self.game.size) else { return };
        s.r.ui.begin(w as f32, h as f32);
        let px = s.r.snapshot(w, h, self.game.frame().as_ref());
        let when = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
        if let Some(l) = &mut self.sitting {
            l.just("saving a picture");
        }
        let p = self.game.store.dir.join("pictures").join(format!("spire-{when}.png"));
        match shot::save_png(&p, w, h, &px) {
            Ok(()) => self.game.toast("Picture saved"),
            Err(e) => {
                log::error!("picture: {e}");
                self.game.toast("The picture could not be saved");
            }
        }
    }

    fn frame(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32();
        self.last = now;
        self.game.update(dt);
        for w in std::mem::take(&mut self.game.wants) {
            match w {
                Want::Quit => self.leave(el),
                Want::Display => self.apply_display(el),
                Want::Quality => {
                    if let Some(s) = &mut self.screen {
                        s.r.set_quality(Quality::level(self.game.set.quality.into()));
                    }
                }
                Want::Vsync => {
                    if let Some(s) = &mut self.screen {
                        s.cfg.present_mode = present(self.game.set.vsync);
                        s.surface.configure(&s.r.gpu.device, &s.cfg);
                    }
                }
                Want::Picture => self.picture = true,
                Want::Report => self.report(),
            }
        }
        for m in self.game.sounds.drain(..) {
            self.ears.send(m);
        }
        self.ears.tend();
        self.mind_mouse();
        if std::mem::take(&mut self.picture) {
            self.take_picture();
        }
        if self.screen.as_ref().is_some_and(|s| s.lost.load(Ordering::Relaxed)) {
            self.rebuilt += 1;
            if self.rebuilt > 3 {
                oops::tell("The Spire has stopped", "The graphics card keeps failing. Your last save is safe.");
                self.failed = true;
                return el.exit();
            }
            self.build_screen(el);
        }
        self.draw();
        self.place_pointer();
    }

    fn draw(&mut self) {
        let (Some(w), Some(s)) = (&self.window, &mut self.screen) else { return };
        let size = w.inner_size();
        if size.width == 0 || size.height == 0 {
            self.hidden = true;
            return;
        }
        if (size.width, size.height) != (s.cfg.width, s.cfg.height) {
            (s.cfg.width, s.cfg.height) = (size.width, size.height);
            s.surface.configure(&s.r.gpu.device, &s.cfg);
        }
        self.game.size = (size.width, size.height);
        if let Some(sim) = &self.game.sim {
            if s.given.as_ref().is_none_or(|g| !Arc::ptr_eq(g, &sim.world)) {
                let t = Instant::now();
                s.r.set_world(&sim.world);
                s.given = Some(sim.world.clone());
                if let Some(l) = &mut self.sitting {
                    l.just("handing the world to the card");
                }
                log::info!("{} handed to the card in {:.2} s", sim.world.name, t.elapsed().as_secs_f32());
            }
        }
        if !s.ready() {
            return;
        }
        use wgpu::CurrentSurfaceTexture as T;
        let tex = match s.surface.get_current_texture() {
            T::Success(t) | T::Suboptimal(t) => t,
            T::Occluded => {
                self.hidden = true;
                return;
            }
            T::Timeout => return,
            other => {
                log::info!("the window's surface wants setting up again: {other:?}");
                s.surface.configure(&s.r.gpu.device, &s.cfg);
                return;
            }
        };
        let back = std::mem::take(&mut self.hidden);
        let t = Instant::now();
        s.r.ui.begin(size.width as f32, size.height as f32);
        pages::draw(&mut self.game, &mut s.r.ui);
        s.r.render(&tex.texture.create_view(&Default::default()), size.width, size.height, self.game.frame().as_ref());
        // The time since the last picture was begun holds that one's drawing, not this one's.
        let drew = self.game.draw_ms;
        self.game.draw_ms = t.elapsed().as_secs_f32() * 1000.0;
        self.game.stats = s.r.stats;
        w.pre_present_notify();
        s.r.gpu.queue.present(tex);
        s.asked.extend(s.r.gpu.queue.submit([]));
        // Time from picture to picture, leaving out time spent out of sight.
        let before = std::mem::replace(&mut self.drawn, t);
        if self.focused && self.shown && !back {
            self.game.frames.push_back((t - before).as_secs_f32() * 1000.0);
            while self.game.frames.len() > 600 {
                self.game.frames.pop_front();
            }
        }
        if let Some(l) = &mut self.sitting {
            if std::mem::take(&mut self.game.saved) {
                l.just("saving the game");
            }
            let (g, set) = (&self.game, &self.game.set);
            let now = format!("{} x {}, {:?}, quality {}, vsync {}, field of view {:.0}", size.width, size.height, set.display, set.quality, if set.vsync { "on" } else { "off" }, set.fov);
            if now != self.told {
                let hz = w.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map_or("unknown".into(), |r| format!("{:.0} Hz", r as f32 / 1000.0));
                l.about = format!("Card: {}\nProcessor: {} threads\nSound: {}\nScreen: {hz}\nSettings: {now}", g.about, std::thread::available_parallelism().map_or(0, |n| n.get()), self.ears.about);
                l.note(now.clone());
                self.told = now;
            }
            let ms = (t - before).as_secs_f32() * 1000.0;
            if self.focused && self.shown && !back {
                l.frame(Frame { ms, sim_ms: g.sim_ms, draw_ms: drew, stats: &g.stats, place: g.place() }, || g.whereabouts());
            }
            l.tend();
        }
        if !self.shown {
            self.shown = true;
            w.set_visible(true);
            w.focus_window();
            let began = self.began;
            log::info!("first picture after {:.2} s", began.elapsed().as_secs_f32());
            // It is only handed over by then; the card still has the whole world to take in.
            s.r.gpu.queue.on_submitted_work_done(move || log::info!("the card had drawn it after {:.2} s", began.elapsed().as_secs_f32()));
        }
    }
}

fn mouse(b: MouseButton) -> Option<Btn> {
    match b {
        MouseButton::Left => Some(Btn::Mouse(0)),
        MouseButton::Right => Some(Btn::Mouse(1)),
        MouseButton::Middle => Some(Btn::Mouse(2)),
        _ => None,
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        self.game.monitors = el
            .available_monitors()
            .enumerate()
            .map(|(i, m)| {
                let s = m.size();
                format!("{}: {} x {}", i + 1, s.width, s.height)
            })
            .collect();
        if self.game.set.monitor >= self.game.monitors.len() {
            self.game.set.monitor = 0;
        }
        // As large as 1280 x 720, or as the screen comfortably allows.
        let want = LogicalSize::<f64>::new(1280.0, 720.0);
        let want = self.monitor(el).map_or(want, |m| {
            let s: LogicalSize<f64> = m.size().to_logical(m.scale_factor());
            LogicalSize::new(want.width.min(s.width * 0.9), want.height.min(s.height * 0.85))
        });
        let at = Window::default_attributes()
            .with_title("The Spire")
            .with_inner_size(want)
            .with_min_inner_size(LogicalSize::new(480.0, 300.0))
            .with_window_icon(icon())
            .with_visible(false)
            .with_fullscreen(self.fullscreen(el));
        #[cfg(windows)]
        let at = {
            use winit::platform::windows::WindowAttributesExtWindows;
            at.with_taskbar_icon(icon())
        };
        match el.create_window(at) {
            Ok(w) => {
                self.windowed.0 = want.to_physical(w.scale_factor());
                self.window = Some(Arc::new(w));
                self.build_screen(el);
            }
            Err(e) => {
                oops::tell("The Spire could not start", &format!("No window could be opened.\n\n{e}"));
                self.failed = true;
                el.exit();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => {
                self.game.save(false);
                self.leave(el);
            }
            WindowEvent::RedrawRequested => self.frame(el),
            WindowEvent::Focused(f) => {
                self.focused = f;
                self.alt = false;
                if !f {
                    self.game.focus_lost();
                }
                self.mind_mouse();
            }
            WindowEvent::Occluded(o) => self.hidden = o,
            WindowEvent::Resized(s) if self.game.set.display == Display::Windowed && s.width > 0 && self.shown => {
                if self.window.as_ref().is_some_and(|w| w.fullscreen().is_none() && !w.is_maximized()) {
                    self.windowed.0 = s;
                }
            }
            WindowEvent::Moved(p) if self.game.set.display == Display::Windowed && self.shown => {
                if self.window.as_ref().is_some_and(|w| w.fullscreen().is_none() && !w.is_maximized() && w.is_minimized() != Some(true)) {
                    self.windowed.1 = Some(p);
                }
            }
            WindowEvent::ModifiersChanged(m) => self.alt = m.state().alt_key(),
            WindowEvent::KeyboardInput { event, is_synthetic, .. } => {
                let PhysicalKey::Code(k) = event.physical_key else { return };
                if let (winit::keyboard::Key::Character(s), ElementState::Pressed) = (&event.logical_key, event.state) {
                    s.chars().take(1).for_each(|c| self.game.typed(k, c));
                }
                match event.state {
                    ElementState::Pressed if is_synthetic => {}
                    ElementState::Pressed if self.alt && k == KeyCode::Enter => {
                        if !event.repeat {
                            self.game.press(Btn::Key(KeyCode::F11), false);
                            self.game.release(Btn::Key(KeyCode::F11));
                        }
                    }
                    ElementState::Pressed => self.game.press(Btn::Key(k), event.repeat),
                    ElementState::Released => self.game.release(Btn::Key(k)),
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if let Some(b) = mouse(button) {
                    match state {
                        ElementState::Pressed => self.game.press(b, false),
                        ElementState::Released => self.game.release(b),
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } if !self.grabbed => self.game.point(position.x as f32, position.y as f32),
            WindowEvent::MouseWheel { delta, .. } => {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                if y != 0.0 {
                    self.game.wheel(y > 0.0);
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = e {
            if self.focused && self.grabbed {
                self.game.motion(delta.0 as f32, delta.1 as f32);
            }
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(w) = self.window.clone() else { return };
        // Out of sight or in the background, go gently.
        if self.hidden || (!self.focused && self.shown) {
            let gap = Duration::from_millis(if self.hidden { 100 } else { 33 });
            if self.last.elapsed() < gap {
                return el.set_control_flow(ControlFlow::WaitUntil(self.last + gap));
            }
        }
        el.set_control_flow(ControlFlow::Poll);
        if self.hidden || !self.shown {
            // Some systems never ask a hidden window to draw.
            self.frame(el);
        } else {
            w.request_redraw();
        }
    }
}

/// A black needle against a low sun.
fn icon() -> Option<winit::window::Icon> {
    const N: i32 = 64;
    let mut px = vec![];
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = ((x - N / 2) as f32 + 0.5, y as f32 + 0.5);
            let k = fy / N as f32;
            let sun = (1.0 - (fx * fx + (fy - 46.0) * (fy - 46.0)).sqrt() / 40.0).max(0.0);
            let mut c = [30.0 + 60.0 * k + 170.0 * sun, 32.0 + 34.0 * k + 90.0 * sun, 48.0 + 14.0 * k + 26.0 * sun];
            if fx.abs() < 1.2 + k * k * 8.0 || fy > 58.0 {
                c = [10.0, 10.0, 14.0];
            }
            px.extend(c.map(|v| v.min(255.0) as u8));
            px.push(255);
        }
    }
    winit::window::Icon::from_rgba(px, N as u32, N as u32).ok()
}

pub fn run(store: Store) -> Result<(), String> {
    let began = Instant::now();
    let el = EventLoop::new().map_err(|e| format!("There is no screen to open a window on.\n\n{e}"))?;
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.to_path_buf()));
    let sitting = Sitting::begin(beside.as_deref(), &store.dir);
    if let Some(s) = &sitting {
        log::info!("performance log: {}", s.path.display());
    }
    let mut app = App {
        game: Game::new(store),
        window: None,
        screen: None,
        ears: Speakers::open(),
        sitting,
        told: String::new(),
        began,
        last: began,
        drawn: began,
        shown: false,
        focused: true,
        hidden: false,
        grabbed: false,
        alt: false,
        put_pointer: false,
        picture: false,
        rebuilt: 0,
        failed: false,
        windowed: (PhysicalSize::new(1280, 720), None),
    };
    el.run_app(&mut app).map_err(|e| format!("The window stopped working.\n\n{e}"))?;
    if let Some(s) = app.sitting.take() {
        s.end(if app.failed { "Stopped by a fault" } else { "Left cleanly" });
    }
    log::info!("left cleanly after {:.0} s", began.elapsed().as_secs_f32());
    if app.failed {
        return Err(String::new());
    }
    Ok(())
}
