use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec};

use crate::disp::{self, Ev as De};
use crate::island::Ev;
use crate::ui::{Act, Slider};
use crate::config::{assets, home};
mod act;
mod events;
mod frame;
mod screens;

use crate::{audio, bar, clip, icons, ipc, island, model, mpris, niri, notify, services, stats, text, theme, watch, wifi};

const FRAME: Duration = Duration::from_micros(6944);
const FRAME_BATT: Duration = Duration::from_micros(16667);
const STATS_EVERY: Duration = Duration::from_secs(3);

fn script(name: &str) -> String {
    assets().join("scripts").join(name).to_string_lossy().into_owned()
}

fn rice(args: &[&str]) {
    let bin = home().join(".local/bin/rice").to_string_lossy().into_owned();
    spawn(&[&[bin.as_str()], args].concat());
}

fn apply_term_opacity(n: u8) {
    let d = home().join(".config/ghostty");
    let _ = std::fs::create_dir_all(&d);
    let _ = std::fs::write(d.join("opacity"), format!("background-opacity = {:.2}\n", n as f32 / 100.0));
    spawn(&["pkill", "-USR2", "-x", "ghostty"]);
}

fn spawn(argv: &[&str]) {
    let _ = Command::new(argv[0]).args(&argv[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|mut c| {
        std::thread::spawn(move || c.wait());
    });
}

fn run_out(argv: &[&str]) -> String {
    Command::new(argv[0]).args(&argv[1..]).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

fn media_pos_us(md: &model::Media) -> i64 {
    let extra = if md.playing { md.at.map(|a| a.elapsed().as_micros() as i64).unwrap_or(0) } else { 0 };
    let p = md.position_us + extra;
    if md.length_us > 0 { p.min(md.length_us) } else { p }
}

fn sound(name: &'static str) {
    crate::sound::play(name);
}

fn rec_parse(out: &str) -> Option<model::Rec> {
    let p: Vec<&str> = out.trim().split('|').collect();
    let state = *p.first()?;
    if state != "rec" && state != "paused" {
        return None;
    }
    Some(model::Rec {
        start: p.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
        paused_total: p.get(3).and_then(|s| s.parse().ok()).unwrap_or(0),
        paused: state == "paused",
    })
}

struct App {
    disp: disp::Display,
    fonts: text::Fonts,
    icons: icons::Icons,
    bar: bar::Bar,
    bar_s: disp::Surface,
    isl: island::Island,
    isl_s: disp::Surface,
    sides: Vec<screens::Side>,
    main_out: String,
    m: model::Model,
    wm: niri::Niri,
    hub: services::Hub,
    grabbed: bool,
    coffee: Option<Child>,
    sw: u16,
    last_frame: Instant,
    resumed: bool,
    worst: Duration,
    frames: u64,
    stats_log: bool,
    /// a recording state was read once: changes after it are sounded
    rec_known: bool,
    times: Vec<f32>,
    walls: crate::walls::Walls,
    walls_s: Option<disp::Surface>,
    menu: Option<(crate::menu::Menu, disp::Surface, bool)>,
    menu_x: i32,
    pointer: bool,
    low_warned: u8,
    /// Day of the year the date line was made for (it changes at midnight, or on waking after it).
    date_day: u32,
    launch_until: Option<Instant>,
    /// Last slider drag: audio reports that arrive within 400 ms keep the dragged value,
    /// so the knob does not jump back while PipeWire catches up.
    held: Option<Instant>,
    seek_at: Option<Instant>,
    /// What game mode changed, to put back: (do not disturb, power profile).
    game_prev: Option<(bool, String)>,
    /// A focus session: when it ends, how long it was, and the do-not-disturb state to put back.
    focus: Option<(Instant, Duration, bool)>,
}

impl App {
    fn waker(&self) -> services::Waker {
        self.hub.waker()
    }

    fn sync_wm(&mut self, now: Instant) {
        let (ws, focused, urgent) = if self.sides.is_empty() { self.wm.workspaces() } else { self.wm.workspaces_on(&self.main_out) };
        self.sync_sides(now);
        self.bar.set_workspaces(ws, focused, now);
        self.bar.set_urgent(urgent);
        let f = self.wm.focus();
        self.set_focus(&f, now);
    }

    fn refresh_win(&mut self, now: Instant) {
        if self.wm.connected() {
            let f = self.wm.focus();
            self.set_focus(&f, now);
        }
    }

    fn set_focus(&mut self, f: &niri::Focus, now: Instant) {
        // the island itself takes no focus; keep the last real window for the window page
        if f.window != 0 {
            self.m.win = f.clone();
            if self.isl.expanded && self.isl.page == "window" {
                self.isl.mark();
            }
        }
        let here = if self.sides.is_empty() { f.clone() } else { self.wm.focus_on(&self.main_out) };
        self.bar.set_focus(&here.title, &here.class, here.fullscreen);
        self.isl.set_hidden(here.fullscreen, now);
    }

    /// Night light for this minute: the schedule while on, neutral when off.
    fn night_light(&mut self) {
        use chrono::Timelike;
        let c = &self.m.cfg;
        let s = if c.night_light {
            let t = chrono::Local::now();
            crate::gamma::strength(t.hour() * 60 + t.minute(), c.night_from, c.night_to)
        } else {
            0.0
        };
        let k = c.night_k;
        self.disp.night_light(s, k);
    }

    fn tick_clock(&mut self) {
        use chrono::Datelike;
        let t = chrono::Local::now();
        let fmt = match (self.m.cfg.clock24, self.m.cfg.seconds) {
            (true, false) => "%H:%M",
            (true, true) => "%H:%M:%S",
            (false, false) => "%-I:%M",
            (false, true) => "%-I:%M:%S",
        };
        self.m.clock = t.format(fmt).to_string();
        if self.m.cfg.night_light {
            self.night_light();
        }
        if t.ordinal() != self.date_day {
            self.date_day = t.ordinal();
            self.m.date = t.format("%A, %-d %B").to_string();
            self.isl.date = self.m.date.clone();
        }
        self.isl.mark();
    }

    fn open(&mut self, page: &'static str, now: Instant) {
        self.m.power_arm.clear();
        if page != "wifi" {
            self.m.pw_for = None;
            self.m.pw_text.clear();
        }
        match page {
            "wifi" => {
                self.wifi_scan();
                self.net_refresh(false);
            }
            "audio" | "main" => self.m.bright = services::brightness(),
            "clip" => {
                self.m.clip_query.clear();
                self.clip_load();
            }
            "record" => self.rec_status(),
            "battery" => services::battery_details(self.waker()),
            // a floating window moved or resized with the mouse sends no event: read it now
            "window" => self.refresh_win(now),
            _ => {}
        }
        if page == "main" {
            self.rec_status();
        }
        self.isl.open(page, now);
    }

    fn toast(&mut self, glyph: &str, label: &str, title: &str, ring: Option<f32>, ms: u64, now: Instant) {
        self.isl.show(island::Toast::plain(glyph, label, title, ring, now + Duration::from_millis(ms)), now);
    }

    /// A window opened while a launch was awaited: follow it to its workspace and say where it is.
    fn launched(&mut self, con_id: i64, ws: i32, class: String, title: String, now: Instant) {
        if ws < 0 {
            return;
        }
        self.launch_until = None;
        let here = self.bar.focused;
        if ws != here {
            self.wm.act(crate::niri::Action::FocusWindow(con_id as u64));
        }
        let app = if class.is_empty() { title } else { class.replace('-', " ") };
        let label = if ws != here { format!("Moved to workspace {ws}") } else { format!("Opened on workspace {ws}") };
        self.toast(&format!("{}", ws), &label, &app, None, 2600, now);
    }

    fn load_look(&mut self) {
        let t = theme::Theme::load();
        let (scene, mood) = theme::rice_look(&t.pal);
        self.m.scene = scene;
        self.m.mood = mood;
        // One look-up at a time. A theme change touches several files, each one a wake-up; a
        // thread per wake-up once ran 93 thumbnail jobs at once and filled the memory. Later
        // requests only mark the running one to go again, reading the state afresh.
        static BUSY: AtomicBool = AtomicBool::new(false);
        static AGAIN: AtomicBool = AtomicBool::new(false);
        AGAIN.store(true, Ordering::SeqCst);
        if BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
        let w = self.waker();
        std::thread::spawn(move || {
            while AGAIN.swap(false, Ordering::SeqCst) {
                let world = std::fs::read_to_string(theme::world_path()).unwrap_or_default().trim().to_owned();
                let cur = std::fs::read_to_string(home().join(".local/state/rice/wallpaper")).unwrap_or_default().trim().to_owned();
                let state = std::fs::read_to_string(home().join(format!(".local/state/rice/world-{world}"))).unwrap_or_default().trim().to_owned();
                let want = if state.is_empty() { cur } else { state };
                if !want.is_empty() {
                    let thumb = run_out(&[&home().join(".local/bin/rice").to_string_lossy(), "world-thumb", &want]).trim().to_owned();
                    let p = std::path::Path::new(&want);
                    let video = p.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "mp4" | "webm" | "mkv" | "mov"));
                    let name = p.file_stem().map(|s| s.to_string_lossy().replace(['-', '_'], " ")).unwrap_or_default();
                    w.send(services::Msg::Wall(name, video, thumb));
                }
                BUSY.store(false, Ordering::SeqCst);
                // a request that came in after the check above but before BUSY cleared
                if !AGAIN.load(Ordering::SeqCst) || BUSY.swap(true, Ordering::SeqCst) {
                    break;
                }
            }
        });
    }

    fn peek_media(&mut self) {
        let lyrics = &self.m.lyrics;
        self.isl.media = self.m.media.as_ref().map(|md| {
            let now_us = media_pos_us(md);
            let pos = if md.length_us > 0 { now_us as f32 / md.length_us as f32 } else { 0.0 };
            let line = crate::lyrics::at(lyrics, now_us / 1000).map(|i| lyrics[i].1.clone()).unwrap_or_default();
            crate::island::NowPlaying { title: crate::lyrics::clean_title(&md.title), artist: md.artist.clone(), pos, playing: md.playing, line }
        });
    }

    fn open_menu(&mut self, key: String, path: String, items: Vec<crate::tray::MenuItem>) {
        if items.is_empty() {
            crate::tray::act(crate::tray::Act::Menu(key, self.menu_x, self.bar_s.height as i32));
            return;
        }
        self.close_menu();
        let m = crate::menu::Menu::new(key, path, items);
        let h = m.height().ceil() as u16 + 2;
        let w = crate::menu::W as u16;
        let x = (self.menu_x - w as i32 / 2).clamp(6, self.sw as i32 - w as i32 - 6) as i16;
        if let Ok(s) = self.disp.create_surface(x, self.bar_s.height as i16 + 2, w, h, "loka-menu") {
            self.menu = Some((m, s, true));
            self.pointer = false;
        }
    }

    fn close_menu(&mut self) {
        if let Some((_, surf, _)) = self.menu.take() {
            self.disp.destroy(surf);
            self.disp.ungrab_pointer();
            self.pointer = false;
            self.disp.ungrab_keyboard();
            self.grabbed = false;
        }
    }

    fn menu_resize(&mut self) {
        if let Some((m, s, dirty)) = self.menu.as_mut() {
            let h = m.height().ceil() as u16 + 2;
            if h != s.height {
                let x = (self.menu_x - crate::menu::W as i32 / 2).clamp(6, self.sw as i32 - crate::menu::W as i32 - 6) as i16;
                if let Ok(ns) = self.disp.create_surface(x, self.bar_s.height as i16 + 2, crate::menu::W as u16, h, "loka-menu") {
                    let old = std::mem::replace(s, ns);
                    self.disp.destroy(old);
                    self.pointer = false;
                    self.grabbed = false;
                }
            }
            *dirty = true;
        }
    }

    fn menu_key(&mut self, ks: u32) {
        let Some((m, _, dirty)) = self.menu.as_mut() else { return };
        match ks {
            0xff54 | 0xff09 | 0x6a => m.step(1),
            0xff52 | 0xfe20 | 0x6b => m.step(-1),
            0xff51 | 0x68 if m.deep() => {
                m.back();
                self.menu_resize();
                return;
            }
            0xff0d | 0xff8d | 0xff53 | 0x6c | 0x20 => {
                let p = m.pick_row(m.hover);
                self.menu_pick(p);
                return;
            }
            0xff1b => {
                self.close_menu();
                return;
            }
            _ => return,
        }
        *dirty = true;
    }

    fn menu_click(&mut self, x: f32, y: f32) {
        let Some((m, s, _)) = self.menu.as_mut() else { return };
        if x < 0.0 || y < 0.0 || x > s.width as f32 || y > s.height as f32 {
            self.close_menu();
            return;
        }
        let p = m.pick(x, y);
        self.menu_pick(p);
    }

    fn menu_pick(&mut self, p: crate::menu::Pick) {
        use crate::menu::Pick;
        let Some((m, _, _)) = self.menu.as_mut() else { return };
        match p {
            Pick::Run(id) => {
                crate::tray::menu_event(m.key.clone(), m.path.clone(), id);
                self.close_menu();
            }
            Pick::Open(i) => {
                m.enter(i);
                self.menu_resize();
            }
            Pick::Back => {
                m.back();
                self.menu_resize();
            }
            Pick::None => {}
        }
    }

    fn open_walls(&mut self, now: Instant) {
        self.isl.close(now);
        if self.walls_s.is_none() {
            let (w, h) = self.disp.screen_size();
            self.walls_s = self.disp.create_surface(0, 0, w, h, "loka-walls").ok();
        }
        let wd = crate::walls::Walls::world_from_name(&self.m.world);
        self.walls.show(wd, now);
    }

    fn close_walls(&mut self) {
        self.walls.hide();
        if let Some(s) = self.walls_s.take() {
            self.disp.destroy(s);
        }
        if self.grabbed {
            self.disp.ungrab_keyboard();
            self.grabbed = false;
        }
    }

    fn walls_act(&mut self, a: crate::walls::WAct, now: Instant) {
        if let Some((world, path)) = self.walls.act(a, now) {
            rice(&["world", world, &path]);
        }
        if !self.walls.open {
            self.close_walls();
        }
    }

    fn walls_key(&mut self, ks: u32, now: Instant) {
        use crate::walls::WAct;
        match ks {
            0xff1b => self.walls_act(WAct::Close, now),
            0xff0d | 0xff8d => self.walls_act(WAct::Apply, now),
            0xff51 | 0x68 | 0x48 => self.walls.step(-1, now),
            0xff53 | 0x6c | 0x4c => self.walls.step(1, now),
            0xff52 | 0x6b | 0x4b | 0xfe20 => self.walls.world_step(-1),
            0xff54 | 0x6a | 0x4a | 0xff09 => self.walls.world_step(1),
            _ => {}
        }
    }

    fn wifi_scan(&mut self) {
        self.m.wifi_busy = true;
        let w = self.waker();
        std::thread::spawn(move || {
            w.send(services::Msg::Nets(wifi::list()));
            wifi::scan();
            std::thread::sleep(Duration::from_secs(4));
            w.send(services::Msg::Nets(wifi::list()));
        });
    }

    /// Hotspot and VPN state for the Network page, read off the main thread.
    fn net_refresh(&mut self, busy: bool) {
        self.m.net_x.busy = busy;
        let w = self.waker();
        std::thread::spawn(move || w.send(services::Msg::NetExtra(wifi::extra())));
    }

    fn wifi_connect(&mut self, ssid: String, pw: Option<String>) {
        self.m.wifi_busy = true;
        let w = self.waker();
        std::thread::spawn(move || {
            let ok = wifi::connect(&ssid, pw.as_deref());
            w.send(services::Msg::WifiDone(ok, ssid));
        });
    }

    fn clip_load(&mut self) {
        let w = self.waker();
        std::thread::spawn(move || w.send(services::Msg::Clip(clip::list())));
    }

    fn rec_status(&mut self) {
        let w = self.waker();
        std::thread::spawn(move || w.send(services::Msg::Rec(rec_parse(&run_out(&[&script("record.sh"), "status"])))));
    }

    fn set_coffee(&mut self, on: bool) {
        if on && self.coffee.is_none() {
            self.coffee = Command::new("systemd-inhibit")
                .args(["--what=idle:sleep:handle-lid-switch", "--who=loka", "--why=Keep awake", "sleep", "infinity"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok();
            self.disp.set_inhibit(self.bar_s.id, true);
        } else if !on {
            if let Some(mut c) = self.coffee.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            self.disp.set_inhibit(self.bar_s.id, false);
        }
        self.m.coffee = self.coffee.is_some();
    }

}


pub fn run() -> disp::Result<()> {
    if let Some(ppi) = niri::panel_ppi(&std::env::var("NIRI_SOCKET").unwrap_or_default()) {
        bar::set_ppi(ppi);
    }
    let mut disp = disp::Display::connect()?;
    let (sw, _) = disp.screen_size();
    let th = theme::Theme::load();
    let bar = bar::Bar::new(sw, th.clone());
    let bar_s = disp.create_surface(0, 0, sw, bar.height(), "loka")?;
    let isl_s = disp.create_surface(((sw - island::SURF_W) / 2) as i16, 0, island::SURF_W, island::SURF_H, "loka-island")?;
    let hub = services::Hub::new()?;
    ipc::serve(hub.waker())?;
    services::start(&hub);
    let cfg = crate::config::Config::load();
    let m = model::Model {
        notifs: notify::load(),
        rec_sys: true,
        dnd: cfg.dnd,
        cfg,
        world: std::fs::read_to_string(theme::world_path()).unwrap_or_default().trim().to_owned(),
        bright: services::brightness(),
        ..Default::default()
    };
    let walls = crate::walls::Walls::new(hub.waker());
    let mut app = App {
        disp,
        fonts: text::Fonts::new(),
        icons: icons::Icons::new(),
        bar,
        bar_s,
        isl: island::Island::new(th),
        isl_s,
        sides: Vec::new(),
        main_out: String::new(),
        m,
        wm: niri::Niri::new(std::env::var("NIRI_SOCKET").unwrap_or_default()),
        hub,
        grabbed: false,
        coffee: None,
        sw,
        last_frame: Instant::now() - FRAME,
        resumed: false,
        worst: Duration::ZERO,
        frames: 0,
        stats_log: std::env::var_os("LOKA_STATS").is_some(),
        rec_known: false,
        times: Vec::new(),
        walls,
        walls_s: None,
        menu: None,
        menu_x: 0,
        pointer: false,
        low_warned: 0,
        date_day: 0,
        launch_until: None,
        held: None,
        seek_at: None,
        game_prev: None,
        focus: None,
    };
    app.sync_screens(Instant::now());
    let mut stats = stats::Stats::new();
    let run = crate::ipc::runtime_dir();
    let watch = watch::Watch::new(&[
        (&home().join(".cache/theme"), watch::THEME, &[]),
        (&home().join(".local/state/rice"), watch::THEME, &[]),
        (&run.join("loka"), watch::REC, &["record.state"]),
    ])?;
    app.rec_status();
    let start = Instant::now();
    app.load_look();
    app.sync_wm(start);
    app.tick_clock();
    stats.sample();
    let mut next_stats = start + STATS_EVERY;
    let mut next_clock = start + Duration::from_secs(60 - chrono::Local::now().timestamp() as u64 % 60);
    let mut next_live = start + Duration::from_secs(1);
    let mut warm_at = Some(start + Duration::from_secs(2));

    loop {
        let now = Instant::now();
        if app.resumed {
            app.resumed = false;
            next_stats = now;
            next_clock = now;
        }
        if now >= next_stats {
            stats.sample();
            app.m.stats = [stats.cpu, stats.mem, stats.igpu];
            app.bar.set_stats(app.m.stats);
            if app.isl.expanded && app.isl.page == "main" {
                app.isl.mark();
            }
            next_stats = now + STATS_EVERY;
        }
        if now >= next_clock {
            app.tick_clock();
            let step = if app.m.cfg.seconds { 1 } else { 60 };
            let ms = chrono::Local::now().timestamp_subsec_millis() as u64;
            let into = (chrono::Local::now().timestamp() as u64 % step) * 1000 + ms;
            next_clock = now + Duration::from_millis(step * 1000 - into.min(step * 1000 - 1));
        }
        let playing = app.m.media.as_ref().map(|m| m.playing).unwrap_or(false);
        let open = app.isl.expanded || app.isl.peek;
        let live = (app.isl.expanded && app.m.rec.is_some()) || playing;
        if live && now >= next_live {
            app.peek_media();
            app.isl.mark();
            let fast = open && playing && !app.m.lyrics.is_empty();
            next_live = now + if fast { Duration::from_millis(250) } else if open { Duration::from_secs(1) } else { Duration::from_secs(4) };
        }
        if warm_at.is_some_and(|t| now >= t) && !app.isl.expanded {
            warm_at = None;
            app.isl.warm(&mut app.fonts, &app.m, now);
        }
        let clock = app.m.clock.clone();
        app.isl.tick(now, &clock);
        if let Some(at) = app.wm.retry_due(now)
            && now >= at && app.wm.connect() {
                app.sync_wm(now);
            }
        let frame = if app.m.battery.as_ref().is_some_and(|b| b.present && !b.plugged) { FRAME_BATT } else { FRAME };
        let side_dirty = app.mirror_sides(now);
        let menu_dirty = app.menu.as_ref().map(|m| m.2).unwrap_or(false);
        if (menu_dirty || side_dirty || app.bar.needs_frame(now) || app.isl.needs_frame(now) || app.walls.needs_frame(now)) && now.duration_since(app.last_frame) >= frame {
            app.frame(now)?;
        }

        let now = Instant::now();
        let mut deadline = next_stats.min(next_clock);
        if let Some(t) = warm_at {
            deadline = deadline.min(t);
        }
        if live {
            deadline = deadline.min(next_live);
        }
        if app.mirror_sides(now) || app.bar.needs_frame(now) || app.isl.needs_frame(now) || app.walls.needs_frame(now) {
            deadline = deadline.min(app.last_frame + frame);
        }
        if let Some(at) = app.wm.retry_due(now) {
            deadline = deadline.min(at);
        }
        if let Some(at) = app.isl.next_wake(now) {
            deadline = deadline.min(at);
        }
        if app.m.rec.is_some_and(|r| !r.paused) || app.focus.is_some() {
            let ms = 1000 - chrono::Utc::now().timestamp_subsec_millis().min(999) as u64;
            deadline = deadline.min(now + Duration::from_millis(ms + 5));
        }
        if let Some(at) = app.disp.wake() {
            deadline = deadline.min(at);
        }
        let pending = app.disp.prepare()?;
        let wait = if pending { Duration::ZERO } else { deadline.saturating_duration_since(now) };
        let ts = Timespec { tv_sec: wait.as_secs() as i64, tv_nsec: wait.subsec_nanos() as i64 };
        let (d_ready, w_ready, i_ready, h_ready) = {
            let xfd = app.disp.fd();
            let wfd = watch.fd();
            let hfd = app.hub.fd();
            let ifd = app.wm.fd();
            let mut fds = [
                PollFd::new(&xfd, PollFlags::IN),
                PollFd::new(&wfd, PollFlags::IN),
                PollFd::new(&hfd, PollFlags::IN),
                PollFd::new(ifd.as_ref().unwrap_or(&xfd), PollFlags::IN),
            ];
            let n = if ifd.is_some() { 4 } else { 3 };
            match rustix::event::poll(&mut fds[..n], Some(&ts)) {
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(e) => return Err(e.into()),
            }
            let r = |i: usize| i < n && !fds[i].revents().is_empty();
            (r(0), r(1), r(3), r(2))
        };
        app.disp.after_poll(d_ready)?;
        let now = Instant::now();
        app.bar.set_rec(app.m.rec.map(|r| (r.elapsed(), r.paused)));
        app.bar.set_dnd(app.m.dnd);
        app.focus_tick(now);
        if h_ready {
            for m in app.hub.drain() {
                app.apply(m, now);
            }
        }
        let changed = if w_ready { watch.drain() } else { 0 };
        if changed & watch::REC != 0 {
            app.rec_status();
        }
        if changed & watch::THEME != 0 {
            let t = theme::Theme::load();
            app.m.world = std::fs::read_to_string(theme::world_path()).unwrap_or_default().trim().to_owned();
            app.bar.set_theme(t.clone());
            app.theme_sides(&t, now);
            app.isl.set_theme(t);
            app.load_look();
            let h = app.bar.height();
            if h != app.bar_s.height {
                app.new_bar();
            }
        }
        if i_ready {
            let c = app.wm.read_events();
            for (id, ws, class, title) in c.opened {
                if app.launch_until.is_some_and(|t| now < t) {
                    app.launched(id as i64, ws, class, title, now);
                }
            }
            if (c.workspaces || c.focus) && app.wm.connected() {
                app.sync_wm(now);
            }
        }
        while let Some(ev) = app.disp.next_event()? {
            let now = Instant::now();
            let bw = app.bar_s.id;
            let iw = app.isl_s.id;
            let mw = app.menu.as_ref().map(|m| m.1.id);
            match ev {
                De::Expose(w) => {
                    if w == bw {
                        app.bar.mark_dirty();
                    } else if let Some(s) = app.side(w) {
                        s.bar.mark_dirty();
                    } else if Some(w) == mw {
                        if let Some(m) = app.menu.as_mut() {
                            m.2 = true;
                        }
                    } else {
                        app.isl.mark();
                    }
                }
                De::Motion(w, x, y) if Some(w) == mw => {
                    if let Some((m, _, dirty)) = app.menu.as_mut()
                        && m.motion(x, y) {
                            *dirty = true;
                        }
                }
                De::Press(w, x, y, _) if Some(w) == mw => app.menu_click(x, y),
                De::Motion(w, x, y) if w == bw => app.bar.motion(x, y),
                De::Motion(w, x, y) if w == iw => {
                    if let Some(Ev::Set(s, v)) = app.isl.motion(x, y, now) {
                        app.slider(s, v, false);
                    }
                }
                De::Leave(w) => {
                    if w == bw {
                        app.bar.leave();
                    } else if w == iw {
                        app.isl.leave_at(now);
                    } else if let Some(s) = app.side(w) {
                        s.bar.leave();
                    }
                }
                De::Press(w, x, y, b) if w == bw => {
                    let r = app.bar.click(x, y, b, now);
                    if std::env::var_os("LOKA_DEBUG").is_some() {
                        eprintln!("loka: bar click {x} {y} b{b} -> {r:?}");
                    }
                    app.bar_click(r, None, now);
                }
                De::Press(w, x, y, b) if w == iw => match app.isl.press(x, y, b, now) {
                    Some(Ev::Act(a)) => app.act(a, now),
                    Some(Ev::Set(s, v)) => app.slider(s, v, false),
                    Some(Ev::Step(s, d)) => app.slider(s, d, true),
                    None => {}
                },
                De::Release(w, x) if w == iw => {
                    if let Some(Ev::Act(a)) = app.isl.release(x, now) {
                        app.act(a, now);
                    }
                }
                De::Press(w, x, y, b) if app.walls_s.as_ref().map(|s| s.id) == Some(w) => match b {
                    4 | 6 => app.walls.step(-1, now),
                    5 | 7 => app.walls.step(1, now),
                    3 => app.walls_act(crate::walls::WAct::Close, now),
                    1 => {
                        if let Some(a) = app.walls.press(x, y) {
                            app.walls_act(a, now);
                        }
                    }
                    _ => {}
                },
                De::Motion(w, x, y) => {
                    if let Some(s) = app.side(w) {
                        s.bar.motion(x, y);
                    }
                }
                De::Press(w, x, y, b) => app.side_press(w, x, y, b, now),
                De::Key(ks, state) => app.key(ks, state, now),
                De::Screens => app.sync_screens(now),
                De::Clipboard(types) => {
                    let class = app.m.win.class.clone();
                    {
                        let t: Vec<&str> = types.iter().map(|s| s.as_str()).collect();
                        if let Some((mime, kind)) = clip::choose(&t, &class)
                            && let Some(fd) = app.disp.receive_clip(mime)
                        {
                            drop(std::thread::spawn(move || {
                                if let Some(data) = crate::wl::read_capped(fd, clip::MAX_BYTES) {
                                    clip::keep(&data, kind);
                                }
                            }));
                        }
                    }
                }
                _ => {}
            }
        }
        app.ensure_grabs();
        app.disp.flush()?;
    }
}

#[cfg(test)]
mod tests {
    use super::rec_parse;

    #[test]
    fn record_status_parses() {
        assert_eq!(rec_parse("idle\n"), None);
        assert_eq!(rec_parse("rec|123|1794681318|4|/x.mp4\n").map(|r| (r.start, r.paused_total, r.paused)), Some((1794681318, 4, false)));
        assert_eq!(rec_parse("paused|123|10|2|/x.mp4\n").map(|r| r.paused), Some(true));
    }
}
