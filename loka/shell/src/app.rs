use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec};

use crate::disp::{self, Ev as De};
use crate::island::Ev;
use crate::ui::{Act, Slider};
use crate::config::{assets, home};
use crate::wm::Wm;
use crate::{audio, bar, clip, i3, icons, ipc, island, model, mpris, notify, services, stats, text, theme, watch, wifi, x11};

const FRAME: Duration = Duration::from_micros(6944);
const FRAME_BATT: Duration = Duration::from_micros(16667);
const STATS_EVERY: Duration = Duration::from_secs(3);

const WORLDS: [&str; 4] = ["signal", "velvet", "prism", "noir"];
const IDLE: [&str; 9] = ["xset", "s", "600", "600", "+dpms", "dpms", "0", "0", "900"];

fn script(name: &str) -> String {
    assets().join("scripts").join(name).to_string_lossy().into_owned()
}

fn rice(args: &[&str]) {
    let bin = home().join(".local/bin/rice").to_string_lossy().into_owned();
    spawn(&[&[bin.as_str()], args].concat());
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
    m: model::Model,
    i3: Wm,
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
    /// What game mode changed, to put back: (do not disturb, power profile, live wallpaper).
    game_prev: Option<(bool, String, String)>,
    /// A focus session: when it ends, how long it was, and the do-not-disturb state to put back.
    focus: Option<(Instant, Duration, bool)>,
}

impl App {
    fn waker(&self) -> services::Waker {
        self.hub.waker()
    }

    fn sync_i3(&mut self, now: Instant) {
        let (ws, focused, urgent) = self.i3.workspaces();
        self.bar.set_workspaces(ws, focused, now);
        self.bar.set_urgent(urgent);
        let f = self.i3.focus();
        self.set_focus(&f, now);
    }

    fn refresh_win(&mut self, now: Instant) {
        if self.i3.connected() {
            let f = self.i3.focus();
            self.set_focus(&f, now);
        }
    }

    fn set_focus(&mut self, f: &i3::Focus, now: Instant) {
        // the island itself takes no focus; keep the last real window for the window page
        if f.window != 0 {
            self.m.win = f.clone();
            if self.isl.expanded && self.isl.page == "window" {
                self.isl.mark();
            }
        }
        self.bar.set_focus(&f.title, &f.class, f.fullscreen);
        self.isl.set_hidden(f.fullscreen, now);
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

    fn follow_launch(&mut self, con_id: i64, now: Instant) {
        if !self.launch_until.is_some_and(|t| now < t) {
            return;
        }
        let Wm::I3(i3) = &mut self.i3 else { return };
        let Some((ws, class, title)) = i3.locate(con_id) else { return };
        self.launched(con_id, ws, class, title, now);
    }

    /// A window opened while a launch was awaited: follow it to its workspace and say where it is.
    fn launched(&mut self, con_id: i64, ws: i32, class: String, title: String, now: Instant) {
        if ws < 0 {
            return;
        }
        self.launch_until = None;
        let here = self.bar.focused;
        if ws != here {
            self.i3.command(&format!("[con_id={con_id}] focus"));
        }
        let app = if class.is_empty() { title } else { class.replace('-', " ") };
        let label = if ws != here { format!("Moved to workspace {ws}") } else { format!("Opened on workspace {ws}") };
        self.toast(&format!("{}", ws), &label, &app, None, 2600, now);
    }

    fn load_look(&mut self) {
        let t = theme::Theme::load();
        let (scene, live, mood) = theme::rice_look(&t.pal);
        self.m.scene = scene;
        self.m.live = live;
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
                let out = run_out(&[&home().join(".local/bin/rice").to_string_lossy(), "world-walls", &world]);
                let state = std::fs::read_to_string(home().join(format!(".local/state/rice/world-{world}"))).unwrap_or_default().trim().to_owned();
                let want = if state.is_empty() { cur } else { state };
                let row = out.lines().map(|l| l.split('|').collect::<Vec<_>>()).find(|p| p.len() >= 3 && p[0] == want);
                if let Some(p) = row {
                    let name = std::path::Path::new(p[0]).file_stem().map(|s| s.to_string_lossy().replace(['-', '_'], " ")).unwrap_or_default();
                    w.send(services::Msg::Wall(name, p[1] == "video", p[2].to_owned()));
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

    fn menu_click(&mut self, x: f32, y: f32) {
        use crate::menu::Pick;
        let Some((m, s, _)) = self.menu.as_mut() else { return };
        if x < 0.0 || y < 0.0 || x > s.width as f32 || y > s.height as f32 {
            self.close_menu();
            return;
        }
        match m.pick(x, y) {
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
            0xff51 | 0x68 => self.walls.step(-1, now),
            0xff53 | 0x6c => self.walls.step(1, now),
            0xff52 | 0x6b | 0xfe20 => self.walls.world_step(-1),
            0xff54 | 0x6a | 0xff09 => self.walls.world_step(1),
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
            if !self.disp.is_wayland() {
                spawn(&["xset", "s", "off", "-dpms"]);
            }
            self.disp.set_inhibit(self.bar_s.id, true);
        } else if !on {
            if let Some(mut c) = self.coffee.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            if !self.disp.is_wayland() {
                spawn(&IDLE);
            }
            self.disp.set_inhibit(self.bar_s.id, false);
        }
        self.m.coffee = self.coffee.is_some();
    }

    fn act(&mut self, a: Act, now: Instant) {
        match a {
            Act::None | Act::Slider(_) => {}
            Act::Page(p) => {
                if self.isl.expanded {
                    self.m.power_arm.clear();
                    if p == "wifi" {
                        self.wifi_scan();
                    }
                    if p == "clip" {
                        self.clip_load();
                    }
                    if p == "battery" {
                        services::battery_details(self.waker());
                    }
                    if p == "window" {
                        self.refresh_win(now);
                    }
                    self.isl.go(p, now);
                } else {
                    self.open(p, now);
                }
            }
            Act::Back => {
                self.m.pw_for = None;
                self.m.pw_text.clear();
                if self.isl.page == self.isl.root {
                    self.isl.close(now);
                } else {
                    self.isl.go(self.isl.root, now);
                }
            }
            Act::Close => self.isl.close(now),
            Act::Cmd(c) => {
                if c == "airplane" {
                    spawn(&["sh", "-c", "if rfkill -n -o SOFT list | grep -qv '^blocked$'; then rfkill block all; else rfkill unblock all; fi"]);
                } else if let Some(wn) = c.strip_prefix("world ") {
                    rice(&["world", wn]);
                } else if c == "worldwalls" {
                    self.open_walls(now);
                } else {
                    self.i3.command(&c);
                }
            }
            Act::Exec(argv) => {
                let v: Vec<&str> = argv.iter().map(|s| s.as_str()).collect();
                spawn(&v);
                self.isl.close(now);
            }
            Act::WifiToggle => {
                let on = self.m.wifi.as_ref().map(|w| w.enabled).unwrap_or(false);
                spawn(&["nmcli", "radio", "wifi", if on { "off" } else { "on" }]);
                crate::sound::toggle(!on);
            }
            Act::WifiScan => {
                self.wifi_scan();
                self.net_refresh(false);
            }
            Act::Hotspot => {
                if !self.m.net_x.busy {
                    self.m.net_x.busy = true;
                    let w = self.waker();
                    std::thread::spawn(move || {
                        if let Err(e) = wifi::hotspot_toggle() {
                            w.send(services::Msg::NetNote(e));
                        }
                        w.send(services::Msg::NetExtra(wifi::extra()));
                    });
                }
            }
            Act::Vpn => {
                let on = !self.m.net_x.vpn.as_ref().is_some_and(|v| v.0);
                if !self.m.net_x.busy {
                    self.m.net_x.busy = true;
                    crate::sound::toggle(on);
                    let w = self.waker();
                    std::thread::spawn(move || {
                        if let Err(e) = wifi::vpn_set(on) {
                            w.send(services::Msg::NetNote(e));
                        }
                        w.send(services::Msg::NetExtra(wifi::extra()));
                    });
                }
            }
            Act::WifiPick(ssid) => {
                let net = self.m.nets.iter().find(|n| n.ssid == ssid).cloned();
                match net {
                    Some(n) if n.connected => drop(std::thread::spawn(wifi::disconnect)),
                    Some(n) if n.known || n.security == "open" => self.wifi_connect(ssid, None),
                    Some(_) => {
                        self.m.pw_for = Some(ssid);
                        self.m.pw_text.clear();
                    }
                    None => {}
                }
            }
            Act::WifiConnectTyped => {
                if let Some(ssid) = self.m.pw_for.take() {
                    let pw = std::mem::take(&mut self.m.pw_text);
                    if !pw.is_empty() {
                        self.wifi_connect(ssid, Some(pw));
                    }
                }
            }
            Act::WifiForget(ssid) => {
                let w = self.waker();
                std::thread::spawn(move || {
                    wifi::forget(&ssid);
                    w.send(services::Msg::WifiDone(true, String::new()));
                });
            }
            Act::BtToggle => {
                services::bt_action("power", None);
                crate::sound::toggle(!self.m.bt.as_ref().is_some_and(|b| b.powered));
            }
            Act::BtScan => {
                self.m.bt_scanning = true;
                services::bt_action("scan", None);
            }
            Act::BtDevice(p) => services::bt_action("toggle", Some(p)),
            Act::Coffee => {
                let on = !self.m.coffee;
                self.set_coffee(on);
                crate::sound::toggle(on);
            }
            Act::Profile(p) => {
                services::set_profile(p);
                self.m.profile = p.to_owned();
            }
            Act::Media(w) => {
                if let Some(md) = &self.m.media {
                    mpris::control(md.bus.clone(), w);
                }
            }
            Act::Sink(n) => audio::control(audio::Ctl::DefaultSink(n)),
            Act::Source(n) => audio::control(audio::Ctl::DefaultSource(n)),
            Act::MuteOut => audio::control(audio::Ctl::ToggleMute),
            Act::MuteIn => audio::control(audio::Ctl::MicMute),
            Act::MuteStream(i) => audio::control(audio::Ctl::StreamMute(i)),
            Act::ClipCopy(id) => {
                if self.disp.is_wayland() {
                    if let Some((mimes, data)) = clip::payload(id) {
                        self.disp.set_clipboard(&mimes, data);
                    }
                } else {
                    std::thread::spawn(move || clip::copy(id));
                }
                self.isl.close(now);
            }
            Act::ClipPlumb(id) => {
                if let Some(item) = self.m.clip.iter().find(|i| i.id == id) {
                    let bin = home().join(".local/bin/plumb").to_string_lossy().into_owned();
                    spawn(&[&bin, &item.text]);
                }
                self.isl.close(now);
            }
            Act::ClipPin(id) => {
                clip::pin(id);
                self.clip_load();
            }
            Act::ClipDelete(id) => {
                clip::delete(id);
                self.clip_load();
            }
            Act::ClipClear => {
                clip::wipe();
                self.m.clip.clear();
            }
            Act::NotifAction(id, key) => {
                notify::invoke(id, &key);
                self.m.notifs.retain(|n| n.id != id);
                notify::save(&self.m.notifs);
                self.isl.close(now);
            }
            Act::NotifDismiss(id) => {
                self.m.notifs.retain(|n| n.id != id);
                notify::closed(id, 2);
                notify::save(&self.m.notifs);
            }
            Act::NotifClear => {
                for n in std::mem::take(&mut self.m.notifs) {
                    notify::closed(n.id, 2);
                }
                notify::save(&self.m.notifs);
            }
            Act::Dnd => {
                self.m.dnd = !self.m.dnd;
                self.m.cfg.dnd = self.m.dnd;
                self.m.cfg.save();
                self.sync_quiet();
                crate::sound::toggle(self.m.dnd);
                // pressed from the keyboard there is nothing else to see, so say it
                if !self.isl.expanded {
                    let what = if self.m.dnd { "On · notifications wait" } else { "Off" };
                    self.isl.show(island::Toast::plain("\u{f0594}", "Do not disturb", what, None, now + Duration::from_millis(1600)), now);
                }
            }
            Act::GameMode => {
                if let Some((dnd, profile, live)) = self.game_prev.take() {
                    self.m.game = false;
                    self.m.dnd = dnd;
                    self.sync_quiet();
                    crate::sound::toggle(false);
                    let p: &'static str = match profile.as_str() { "power-saver" => "power-saver", "performance" => "performance", _ => "balanced" };
                    services::set_profile(p);
                    self.m.profile = p.to_owned();
                    let live = if live.is_empty() { "on".to_owned() } else { live };
                    if self.m.niri {
                        // niri composites itself: there is no picom to bring back
                        rice(&["live", &live]);
                    } else {
                        spawn(&["sh", "-c", &format!("~/.config/i3/scripts/compositor.sh; rice live {live}")]);
                    }
                    self.isl.show(island::Toast::plain("\u{f0297}", "Game mode", "Off", None, now + Duration::from_millis(1800)), now);
                } else {
                    crate::sound::toggle(true);
                    self.game_prev = Some((self.m.dnd, self.m.profile.clone(), self.m.live.clone()));
                    self.m.game = true;
                    self.m.dnd = true;
                    services::set_profile("performance");
                    self.m.profile = "performance".into();
                    let what = if self.m.niri {
                        rice(&["live", "off"]);
                        "On: live wallpaper off"
                    } else {
                        spawn(&["sh", "-c", "pkill -x picom; rice live off"]);
                        "On: compositor and live wallpaper off"
                    };
                    self.isl.show(island::Toast::plain("\u{f0297}", "Game mode", what, None, now + Duration::from_millis(2200)), now);
                }
            }
            Act::NightLight => {
                self.m.cfg.night_light = !self.m.cfg.night_light;
                self.m.cfg.save();
                crate::sound::toggle(self.m.cfg.night_light);
                self.night_light();
            }
            Act::LiveToggle => rice(&["live", "toggle"]),
            Act::MoodToggle => rice(&["mode", "next"]),
            Act::Clock24 => {
                self.m.cfg.clock24 = !self.m.cfg.clock24;
                self.m.cfg.save();
                self.tick_clock();
            }
            Act::Seconds => {
                self.m.cfg.seconds = !self.m.cfg.seconds;
                self.m.cfg.save();
                self.tick_clock();
            }
            Act::Sounds => {
                self.m.cfg.sounds = !self.m.cfg.sounds;
                self.m.cfg.save();
            }
            Act::ToastSecs(n) => {
                self.m.cfg.toast_secs = n;
                self.m.cfg.save();
            }
            Act::TermOpacity(n) => {
                self.m.cfg.term_opacity = n;
                self.m.cfg.save();
                let d = home().join(".config/ghostty");
                let _ = std::fs::create_dir_all(&d);
                let _ = std::fs::write(d.join("opacity"), format!("background-opacity = {:.2}\n", n as f32 / 100.0));
                spawn(&["pkill", "-USR2", "-x", "ghostty"]);
            }
            Act::CalShift(d) => self.m.cal_shift = if d == 0 { 0 } else { self.m.cal_shift + d },
            Act::Power(id) => {
                let confirm = matches!(id, "logout" | "reboot" | "poweroff");
                if confirm && self.m.power_arm != id {
                    self.m.power_arm = id.to_owned();
                    sound("arm");
                } else {
                    self.m.power_arm.clear();
                    self.isl.close(now);
                    match id {
                        "lock" => spawn(&[&home().join("dotfiles/lockscreen/lock.sh").to_string_lossy()]),
                        "suspend" => spawn(&["systemctl", "suspend"]),
                        "logout" => self.i3.command("exit"),
                        "reboot" => spawn(&["systemctl", "reboot"]),
                        "poweroff" => spawn(&["systemctl", "poweroff"]),
                        _ => {}
                    }
                }
            }
            Act::RecPause => self.rec_cmd(vec!["pause".into()]),
            Act::TrayOpen(key, x) => {
                let off = (self.sw as i32 - island::SURF_W as i32) / 2 + (island::SURF_W as i32 - 540) / 2;
                self.menu_x = off + x;
                self.isl.close(now);
                crate::tray::fetch_menu(key, self.waker());
            }
            Act::RecSys => self.m.rec_sys = !self.m.rec_sys,
            Act::RecMic => self.m.rec_mic = !self.m.rec_mic,
            Act::RecMicDev(d) => {
                self.m.rec_mic_dev = d;
                self.m.rec_mic = true;
            }
            Act::Record => {
                let active = self.m.rec.is_some();
                let dir = home().join("Videos").to_string_lossy().into_owned();
                if active {
                    self.rec_cmd(vec!["stop".into()]);
                } else {
                    self.rec_cmd(vec![
                        "start".into(),
                        "60".into(),
                        dir,
                        if self.m.rec_sys { "1".into() } else { "0".into() },
                        if self.m.rec_mic { "1".into() } else { "0".into() },
                        self.m.rec_mic_dev.clone(),
                        String::new(),
                    ]);
                }
            }
        }
        self.isl.mark();
    }

    /// Tell the sound player what Do not Disturb and game mode are now (before a sound that
    /// answers turning them on or off).
    fn sync_quiet(&self) {
        use std::sync::atomic::Ordering::Relaxed;
        crate::sound::DND.store(self.m.dnd, Relaxed);
        crate::sound::GAME.store(self.m.game, Relaxed);
    }

    fn rec_cmd(&mut self, args: Vec<String>) {
        let script = script("record.sh");
        let w = self.waker();
        std::thread::spawn(move || {
            let _ = Command::new(&script).args(&args).stdout(Stdio::null()).stderr(Stdio::null()).status();
            std::thread::sleep(Duration::from_millis(400));
            let out = run_out(&[&script, "status"]);
            w.send(services::Msg::Rec(rec_parse(&out)));
        });
        self.isl.mark();
    }

    fn slider(&mut self, s: Slider, v: f32, step: bool) {
        if !step {
            self.held = Some(Instant::now());
        }
        match s {
            Slider::Volume => {
                if step {
                    audio::control(audio::Ctl::Step(v));
                } else {
                    audio::control(audio::Ctl::Set(v));
                    if let Some(vol) = self.m.vol.as_mut() {
                        vol.level = v;
                        vol.muted = false;
                    }
                }
            }
            Slider::Mic => {
                let cur = self.m.mic.map(|m| m.level).unwrap_or(0.0);
                let t = if step { cur + v } else { v };
                audio::control(audio::Ctl::MicSet(t));
                if let Some(m) = self.m.mic.as_mut() {
                    m.level = t.clamp(0.0, 1.0);
                }
            }
            Slider::Bright => {
                let t = if step { self.m.bright + v } else { v }.clamp(0.01, 1.0);
                self.m.bright = t;
                services::set_brightness(t);
            }
            Slider::Seek => {
                let Some(md) = self.m.media.as_mut() else { return };
                if md.length_us <= 0 {
                    return;
                }
                let cur = media_pos_us(md);
                let to = if step { cur + (v * 100.0) as i64 * 1_000_000 } else { (v.clamp(0.0, 1.0) as f64 * md.length_us as f64) as i64 }.clamp(0, md.length_us - 1);
                md.position_us = to;
                md.at = Some(Instant::now());
                let due = self.seek_at.is_none_or(|t| t.elapsed() >= Duration::from_millis(120));
                if due || step {
                    self.seek_at = Some(Instant::now());
                    mpris::seek(md.bus.clone(), md.track.clone(), to);
                }
                self.peek_media();
            }
            Slider::Stream(i) => {
                let cur = self.m.streams.iter().find(|x| x.index == i).map(|x| x.level).unwrap_or(0.0);
                let t = if step { cur + v } else { v }.clamp(0.0, 1.5);
                audio::control(audio::Ctl::StreamSet(i, t));
                if let Some(x) = self.m.streams.iter_mut().find(|x| x.index == i) {
                    x.level = t;
                }
            }
        }
        self.isl.mark();
    }

    fn toggle_page(&mut self, page: &'static str, now: Instant) {
        if page == "worldwalls" && self.walls.open {
            self.close_walls();
        } else if page == "worldwalls" {
            self.open_walls(now);
        } else if self.isl.expanded && self.isl.page == page {
            self.isl.close(now);
        } else if self.isl.expanded {
            self.act(Act::Page(page), now);
        } else {
            self.open(page, now);
        }
    }

    /// End the focus session: put do-not-disturb back, and say so if it ran its course.
    fn focus_end(&mut self, finished: bool, now: Instant) {
        let Some((_, total, prev)) = self.focus.take() else { return };
        self.m.dnd = prev;
        if finished {
            let mins = total.as_secs().div_ceil(60);
            // the one reward on the desktop: it plays its own sound, the notification stays quiet
            spawn(&["notify-send", "-a", "Focus", "-i", "alarm-symbolic", "-h", "boolean:suppress-sound:true", "Focus done", &format!("{mins} min. Time for a break.")]);
            sound("complete");
        } else {
            self.toast("\u{f051f}", "Focus", "stopped", None, 1500, now);
            sound("off");
        }
        self.bar.set_session(None);
    }

    fn focus_tick(&mut self, now: Instant) {
        if let Some((end, total, _)) = self.focus {
            if now >= end {
                self.focus_end(true, now);
            } else {
                let left = end.saturating_duration_since(now);
                self.bar.set_session(Some((left.as_secs() as i64 + 1, left.as_secs_f32() / total.as_secs_f32())));
            }
        }
    }

    fn config_reload(&mut self) {
        let new = crate::config::Config::load();
        let old = std::mem::replace(&mut self.m.cfg, new.clone());
        if old.clock24 != new.clock24 || old.seconds != new.seconds {
            self.tick_clock();
        }
        if old.dnd != new.dnd {
            self.m.dnd = new.dnd;
            self.sync_quiet();
        }
        if (old.night_light, old.night_from, old.night_to, old.night_k) != (new.night_light, new.night_from, new.night_to, new.night_k) {
            self.night_light();
        }
        if old.term_opacity != new.term_opacity {
            let d = home().join(".config/ghostty");
            let _ = std::fs::create_dir_all(&d);
            let _ = std::fs::write(d.join("opacity"), format!("background-opacity = {:.2}\n", new.term_opacity as f32 / 100.0));
            spawn(&["pkill", "-USR2", "-x", "ghostty"]);
        }
    }

    fn ipc(&mut self, line: &str, now: Instant) {
        let (cmd, arg) = line.split_once(' ').unwrap_or((line, ""));
        let page = match cmd {
            "controls" => "main",
            "wifi" => "wifi",
            "bluetooth" => "bt",
            "audio" => "audio",
            "notifications" => "notif",
            "calendar" => "cal",
            "clipboard" => "clip",
            "powermenu" => "power",
            "settings" => "settings",
            "battery" => "battery",
            "record" => "record",
            "window" => "window",
            "worlds" => "worldwalls",
            _ => "",
        };
        if !page.is_empty() {
            return self.toggle_page(page, now);
        }
        match cmd {
            "close" => {
                self.isl.close(now);
                if self.walls.open {
                    self.close_walls();
                }
            }
            "dnd" => self.act(Act::Dnd, now),
            // focus [MINUTES|stop]: notifications held, a countdown in the bar, a chime at the end
            "focus" => match arg.trim() {
                "stop" | "off" => self.focus_end(false, now),
                "" | "toggle" if self.focus.is_some() => self.focus_end(false, now),
                a => {
                    // minutes, or seconds with an "s" (focus 90s)
                    let secs = match a.strip_suffix('s') {
                        Some(n) => n.parse::<u64>().unwrap_or(1500),
                        None => a.parse::<u64>().unwrap_or(25) * 60,
                    }
                    .clamp(5, 36_000);
                    let mins = secs.div_ceil(60);
                    let prev = self.focus.take().map(|f| f.2).unwrap_or(self.m.dnd);
                    let total = Duration::from_secs(secs);
                    self.focus = Some((now + total, total, prev));
                    self.m.dnd = true;
                    self.toast("\u{f051f}", "Focus", &format!("{mins} min · notifications held"), Some(1.0), 2200, now);
                    sound("on");
                }
            },
            "nightlight" => self.act(Act::NightLight, now),
            "gamemode" => self.act(Act::GameMode, now),
            "recordToggle" => self.act(Act::Record, now),
            "worldNext" => {
                let cur = WORLDS.iter().position(|w| *w == self.m.world).unwrap_or(0);
                rice(&["world", WORLDS[(cur + 1) % WORLDS.len()]]);
            }
            "sounds" => crate::sound::reload(),
            // the Settings app wrote ~/.config/loka/shell.json: take it in and apply what changed
            "config" => self.config_reload(),
            "launched" => self.launch_until = Some(now + Duration::from_secs(12)),
            "shotCopied" => {
                let name = std::path::Path::new(arg).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                spawn(&["notify-send", "-a", "Screenshot", "-i", arg, "-h", "int:transient:1", "-h", "string:sound-name:screen-capture", "Screenshot", &format!("Copied to the clipboard · {name}")]);
            }
            "brightness" => {
                let v = arg.parse::<f32>().unwrap_or(0.0) / 100.0;
                self.m.bright = v;
                self.isl.show_osd("bright", v, false, now);
            }
            _ => {}
        }
        self.isl.mark();
    }

    fn apply(&mut self, msg: services::Msg, now: Instant) {
        use services::Msg;
        match msg {
            Msg::Battery(b) => {
                if let Some(prev) = self.m.battery.clone()
                    && b.plugged && !prev.plugged {
                        self.toast("\u{f0084}", "Charging", &format!("{}%", b.pct), Some(b.pct as f32 / 100.0), 2300, now);
                        sound("charge");
                    }
                if b.present {
                    if b.plugged || b.pct > 20 {
                        self.low_warned = 0;
                    } else if b.pct <= 5 && self.low_warned < 2 {
                        self.low_warned = 2;
                        spawn(&["notify-send", "-u", "critical", "-a", "Battery", "-i", "battery-caution", &format!("Battery {}%", b.pct), "Plug in now. The laptop shuts down at 2% and unsaved work is lost."]);
                        // the notification plays the alert; once more, so 5 % is not the same as 15 %
                        crate::sound::play_after("alert", 900);
                    } else if b.pct <= 15 && self.low_warned < 1 {
                        self.low_warned = 1;
                        let mut t = island::Toast::plain("\u{f0083}", "Low battery", &format!("{}% left · plug in soon", b.pct), Some(b.pct as f32 / 100.0), now + Duration::from_millis(3500));
                        t.force = true;
                        self.isl.show(t, now);
                        sound("alert");
                    }
                }
                self.m.battery = b.present.then_some(b.clone());
                self.bar.apply(Msg::Battery(b));
            }
            Msg::Wifi(w) => {
                if let Some(prev) = self.m.wifi.clone() {
                    if !w.ssid.is_empty() && w.ssid != prev.ssid {
                        self.toast("\u{f0928}", "Connected", &w.ssid, Some(w.strength as f32 / 100.0), 2500, now);
                        sound("connect");
                        let ssid = w.ssid.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_millis(2500));
                            let _ = Command::new(script("captive.sh")).arg(ssid).stdout(Stdio::null()).stderr(Stdio::null()).status();
                        });
                    } else if w.ssid.is_empty() && !prev.ssid.is_empty() && w.enabled {
                        self.toast("\u{f092b}", "Disconnected", &prev.ssid, None, 2500, now);
                        sound("disconnect");
                    }
                }
                self.m.wifi = Some(w.clone());
                self.bar.apply(Msg::Wifi(w));
            }
            Msg::Bt(b) => {
                if let Some(prev) = self.m.bt.clone() {
                    if !b.connected.is_empty() && b.connected != prev.connected {
                        let ring = (b.battery >= 0).then(|| b.battery as f32 / 100.0);
                        self.toast("\u{f00b1}", "Connected", &b.connected, ring, 2500, now);
                        sound("connect");
                    } else if b.connected.is_empty() && !prev.connected.is_empty() {
                        self.toast("\u{f00af}", "Disconnected", &prev.connected, None, 2500, now);
                        sound("disconnect");
                    }
                }
                self.m.bt = Some(b.clone());
                self.bar.apply(Msg::Bt(b));
            }
            Msg::BtDevs(d) => {
                self.m.bt_devs = d;
                self.m.bt_scanning = false;
            }
            Msg::Audio(mut a) => {
                // a new default output (headphones plugged in, Bluetooth connected): say which
                let was = self.m.sinks.iter().find(|d| d.default).map(|d| d.label.clone());
                let is = a.sinks.iter().find(|d| d.default).map(|d| d.label.clone());
                if let (Some(w), Some(i)) = (&was, &is)
                    && w != i {
                        self.isl.show(island::Toast::plain("\u{f02cb}", "Now using", i, None, now + Duration::from_millis(2500)), now);
                    }
                if self.held.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(400)) {
                    if let (Some(o), Some(p)) = (a.out.as_mut(), self.m.vol) {
                        o.level = p.level;
                        o.muted = p.muted;
                    }
                    if let (Some(o), Some(p)) = (a.mic.as_mut(), self.m.mic) {
                        o.level = p.level;
                    }
                    for s in a.streams.iter_mut() {
                        if let Some(p) = self.m.streams.iter().find(|x| x.index == s.index) {
                            s.level = p.level;
                        }
                    }
                }
                if let (Some(o), Some(prev)) = (a.out, self.m.vol) {
                    let moved = (o.level - prev.level).abs() > 0.004 || o.muted != prev.muted;
                    if moved && !self.isl.expanded {
                        self.isl.show_osd("vol", o.level, o.muted, now);
                        // the level you will hear, like macOS: the tick plays at the new volume
                        if !o.muted {
                            crate::sound::play_level(o.level);
                        }
                    }
                }
                if let (Some(m), Some(prev)) = (a.mic, self.m.mic)
                    && m.muted != prev.muted
                {
                    crate::sound::toggle(!m.muted);
                }
                self.m.vol = a.out;
                self.m.mic = a.mic;
                self.m.sinks = a.sinks;
                self.m.sources = a.sources;
                self.m.streams = a.streams;
                if let Some(v) = a.out {
                    self.bar.apply(Msg::Volume(v));
                }
            }
            Msg::Volume(v) => self.bar.apply(Msg::Volume(v)),
            Msg::Tray(t) => {
                self.m.tray = t.clone();
                self.bar.apply(Msg::Tray(t));
            }
            Msg::TrayMenu(k, p, items) => self.open_menu(k, p, items),
            Msg::NetExtra(x) => {
                // the hotspot came on or went off: say it with the on and off sounds (the
                // script's notification is quiet about it under loka)
                let was = self.m.net_x.hotspot.starts_with("on ");
                let now_on = x.hotspot.starts_with("on ");
                if was != now_on && !self.m.net_x.hotspot.is_empty() {
                    crate::sound::toggle(now_on);
                }
                self.m.net_x = x;
            }
            Msg::NetNote(e) => {
                self.m.net_x.busy = false;
                self.isl.show_toast("Network", &e, 5, now);
            }
            Msg::Nets(n) => {
                self.m.nets = n;
                self.m.wifi_busy = false;
            }
            Msg::WifiDone(ok, ssid) => {
                self.m.wifi_busy = false;
                if !ok && !ssid.is_empty() {
                    self.isl.show_toast("Wi-Fi", &format!("Could not connect to {ssid}"), 4, now);
                }
                self.wifi_scan();
            }
            Msg::Media(md) => {
                let art = md.as_ref().map(|m| m.art.clone()).unwrap_or_default();
                if art != self.m.art_key {
                    self.m.art_key = art.clone();
                    self.m.art = None;
                    self.m.art_big = None;
                    self.m.art_dot = None;
                    self.isl.art = None;
                    self.isl.art_dot = None;
                    if !art.is_empty() {
                        let w = self.waker();
                        std::thread::spawn(move || {
                            let paths: Vec<String> = [("44", "10"), ("72", "14"), ("26", "13")].iter().map(|(s, r)| run_out(&["loka-art", &art, s, r]).trim().to_owned()).collect();
                            w.send(Msg::Art(art, paths.join("\n")));
                        });
                    }
                }
                let key = md.as_ref().map(|m| format!("{}|{}", m.title, m.artist)).unwrap_or_default();
                if key != self.m.lyrics_key {
                    self.m.lyrics_key = key.clone();
                    self.m.lyrics.clear();
                    if let Some(m) = md.as_ref() {
                        let (t, a, len) = (m.title.clone(), m.artist.clone(), m.length_us);
                        let w = self.waker();
                        let _ = std::thread::Builder::new().name("loka-lyrics".into()).stack_size(256 * 1024).spawn(move || {
                            w.send(Msg::Lyrics(key, crate::lyrics::fetch(&t, &a, len)));
                        });
                    }
                }
                self.m.media = md;
                self.peek_media();
                self.isl.retarget_now();
            }
            Msg::Art(key, paths) => {
                if key == self.m.art_key {
                    let p: Vec<&str> = paths.lines().collect();
                    let load = |i: usize, s: u32| p.get(i).filter(|x| !x.is_empty()).and_then(|x| icons::render_path(std::path::Path::new(x), s));
                    self.m.art = load(0, 44);
                    self.m.art_big = load(1, 72);
                    self.m.art_dot = load(2, 26);
                    self.isl.art = self.m.art.clone();
                    self.isl.art_dot = self.m.art_dot.clone();
                    self.isl.mark();
                }
            }
            Msg::Lyrics(key, lines) => {
                if key == self.m.lyrics_key {
                    self.m.lyrics = lines;
                    self.peek_media();
                    self.isl.mark();
                }
            }
            Msg::Profile(p) => self.m.profile = p,
            Msg::Notify(n, timeout) => {
                if let Some(i) = self.m.notifs.iter().position(|x| x.id == n.id) {
                    self.m.notifs[i] = n.clone();
                } else {
                    self.m.notifs.push(n.clone());
                }
                if self.m.notifs.len() > 50 {
                    self.m.notifs.remove(0);
                }
                notify::save(&self.m.notifs);
                // the sender's sound-name wins (a failed action is "denied" even when critical);
                // what Do not Disturb holds back is decided in sound.rs
                match n.sound {
                    Some("") => {}
                    Some(s) => sound(s),
                    None => sound(if n.critical { "alert" } else { "notify" }),
                }
                if !self.m.dnd || n.critical {
                    let secs = if n.critical { 10 } else if timeout > 0 { (timeout as u64 / 1000).clamp(2, 10) } else { self.m.cfg.toast_secs };
                    let action = n.actions.iter().find(|(k, _)| k != "default").cloned();
                    let has_default = n.actions.iter().any(|(k, _)| k == "default");
                    self.isl.show(island::Toast {
                        glyph: if n.critical { "\u{f0026}".into() } else { "\u{f009a}".into() },
                        // the app's name above the title, as on a Mac
                        label: if n.app.is_empty() || n.app.eq_ignore_ascii_case(&n.summary) { String::new() } else { n.app.clone() },
                        title: n.summary.clone(),
                        body: n.body.clone(),
                        ring: None,
                        notif: Some(n.id),
                        action,
                        default_action: has_default,
                        force: n.critical,
                        until: now + Duration::from_secs(if n.actions.is_empty() { secs } else { secs.max(8) }),
                    }, now);
                }
            }
            Msg::NotifClose(id) => {
                self.m.notifs.retain(|n| n.id != id);
                notify::save(&self.m.notifs);
            }
            Msg::Ipc(l) => self.ipc(&l, now),
            Msg::Rec(r) => {
                if self.rec_known {
                    match (&self.m.rec, &r) {
                        (None, Some(_)) => sound("recstart"),
                        (Some(_), None) => sound("recstop"),
                        (Some(a), Some(b)) if a.paused != b.paused => crate::sound::toggle(!b.paused),
                        _ => {}
                    }
                }
                self.rec_known = true;
                self.m.rec = r;
            }
            Msg::Resumed => {
                self.resumed = true;
                self.rec_status();
            }
            Msg::Clip(c) => {
                self.m.clip_thumbs.retain(|id, _| c.iter().any(|i| i.id == *id));
                for i in c.iter().take(20) {
                    if let Some(path) = &i.image
                        && !self.m.clip_thumbs.contains_key(&i.id)
                        && let Some(p) = icons::load_scaled(path, 64)
                    {
                        self.m.clip_thumbs.insert(i.id, p);
                    }
                }
                self.m.clip = c;
            }
            Msg::BatDetails(d) => self.m.batdet = Some(d),
            Msg::WallItems(world, items) => self.walls.set_items(world, items),
            Msg::Wall(name, video, thumb) => {
                self.m.wall_name = name;
                self.m.wall_video = video;
                self.m.wall_thumb = icons::load_scaled(std::path::Path::new(&thumb), 224);
            }
        }
        self.isl.mark();
    }

    fn key(&mut self, ks: u32, state: u16, now: Instant) {
        if std::env::var_os("LOKA_DEBUG").is_some() {
            eprintln!("loka: key state {state} keysym {ks:#x} page {} grabbed {}", self.isl.page, self.grabbed);
        }
        if self.menu.is_some() {
            if ks == 0xff1b {
                self.close_menu();
            }
            return;
        }
        if self.walls.open {
            self.walls_key(ks, now);
            return;
        }
        match ks {
            0xff1b => {
                if self.m.pw_for.is_some() {
                    self.m.pw_for = None;
                    self.m.pw_text.clear();
                } else if self.isl.page != self.isl.root {
                    self.isl.go(self.isl.root, now);
                } else {
                    self.isl.close(now);
                }
            }
            0xff0d | 0xff8d => {
                if self.m.pw_for.is_some() {
                    self.act(Act::WifiConnectTyped, now);
                } else if let Some(h) = self.isl.focused() {
                    self.act(h.act, now);
                } else if self.isl.page == "clip" {
                    let q = self.m.clip_query.to_lowercase();
                    if let Some(id) = self.m.clip.iter().find(|i| q.is_empty() || i.text.to_lowercase().contains(&q)).map(|i| i.id) {
                        self.act(Act::ClipCopy(id), now);
                    }
                }
            }
            0xff08 => {
                if self.isl.page == "clip" {
                    self.m.clip_query.pop();
                } else {
                    self.m.pw_text.pop();
                }
            }
            0xff55 if self.isl.page == "cal" => self.m.cal_shift -= 1,
            0xff56 if self.isl.page == "cal" => self.m.cal_shift += 1,
            0xff09 | 0xff54 => self.isl.move_focus(1),
            0xfe20 | 0xff52 => self.isl.move_focus(-1),
            0xff51 | 0xff53 => {
                let d = if ks == 0xff53 { 1.0 } else { -1.0 };
                match self.isl.focused() {
                    Some(h) => match h.act {
                        Act::Slider(sl) => self.slider(sl, 0.05 * d, true),
                        _ => self.isl.move_focus(d as i32),
                    },
                    None if self.isl.page == "cal" => self.m.cal_shift += d as i32,
                    None => self.isl.move_focus(d as i32),
                }
            }
            0x20 if self.isl.page != "clip" && self.m.pw_for.is_none() => {
                if let Some(h) = self.isl.focused() {
                    self.act(h.act, now);
                }
            }
            _ => {
                if state & 0x4 == 0
                    && let Some(c) = x11::keysym_char(ks)
                {
                    if self.m.pw_for.is_some() {
                        self.m.pw_text.push(c);
                    } else if self.isl.page == "clip" {
                        self.m.clip_query.push(c);
                    }
                }
            }
        }
        self.isl.mark();
    }

    fn frame(&mut self, now: Instant) -> disp::Result<()> {
        let t0 = Instant::now();
        let mut drew = false;
        self.bar.set_open_page(if self.isl.expanded { Some(self.isl.page) } else { None });
        self.sync_quiet();
        if self.bar.needs_frame(now) {
            let d = self.bar.render(&mut self.bar_s.pixmap, &mut self.fonts, &mut self.icons, now);
            self.disp.present(&mut self.bar_s, d)?;
            self.disp.set_input_region(&self.bar_s, self.bar.input_rects())?;
            drew = true;
        }
        if self.isl.needs_frame(now) {
            self.isl.last_content_ms = 0.0;
            let ta = Instant::now();
            let d = self.isl.render(&mut self.isl_s.pixmap, &mut self.fonts, &self.m, now);
            let tb = Instant::now();
            self.disp.present(&mut self.isl_s, d)?;
            self.disp.set_input_region(&self.isl_s, &self.isl.input_rects(now))?;
            let tc = Instant::now();
            drew = true;
            if self.stats_log && (tc - ta).as_secs_f32() > 0.007 {
                eprintln!(
                    "loka: slow island frame page={} content {:.2} draw {:.2} present {:.2} ms",
                    self.isl.page,
                    self.isl.last_content_ms,
                    (tb - ta).as_secs_f32() * 1000.0 - self.isl.last_content_ms,
                    (tc - tb).as_secs_f32() * 1000.0
                );
            }
        }
        let th = self.isl.pal;
        if let Some((m, s, dirty)) = self.menu.as_mut()
            && *dirty {
                let d = m.render(&mut s.pixmap, &mut self.fonts, &th);
                self.disp.present(s, d)?;
                *dirty = false;
                drew = true;
            }
        if self.walls.needs_frame(now) {
            if let Some(ws) = self.walls_s.as_mut() {
                let d = self.walls.render(&mut ws.pixmap, &mut self.fonts, now);
                self.disp.present(ws, d)?;
            }
            drew = true;
        }
        if drew {
            let dt = t0.elapsed();
            self.worst = self.worst.max(dt);
            self.frames += 1;
            self.last_frame = now;
            if self.stats_log {
                self.times.push(dt.as_secs_f32() * 1000.0);
                if self.times.len() >= 120 {
                    let mut t = std::mem::take(&mut self.times);
                    t.sort_by(|a, b| a.total_cmp(b));
                    let p = |q: f32| t[((t.len() - 1) as f32 * q) as usize];
                    eprintln!("loka: frames {} p50 {:.2} p99 {:.2} max {:.2} ms", self.frames, p(0.5), p(0.99), t[t.len() - 1]);
                }
            }
        }
        Ok(())
    }

    fn ensure_grabs(&mut self) {
        if let Some((_, s, _)) = &self.menu {
            if !self.pointer {
                self.pointer = self.disp.grab_pointer(s);
                if std::env::var_os("LOKA_DEBUG").is_some() {
                    eprintln!("loka: menu pointer grab {}", self.pointer);
                }
            }
            if !self.grabbed {
                self.grabbed = self.disp.grab_keyboard(s);
                if std::env::var_os("LOKA_DEBUG").is_some() {
                    eprintln!("loka: menu keyboard grab {}", self.grabbed);
                }
            }
        } else if self.walls.open {
            if !self.grabbed
                && let Some(ws) = &self.walls_s {
                    self.grabbed = self.disp.grab_keyboard(ws);
                }
        } else if self.isl.expanded {
            if !self.grabbed {
                self.grabbed = self.disp.grab_keyboard(&self.isl_s);
            }
            if !self.pointer {
                self.pointer = self.disp.grab_pointer(&self.isl_s);
            }
        } else {
            if !self.m.clip_thumbs.is_empty() {
                self.m.clip_thumbs.clear();
                self.m.clip_thumbs.shrink_to_fit();
            }
            if self.grabbed {
                self.disp.ungrab_keyboard();
                self.grabbed = false;
            }
            if self.pointer {
                self.disp.ungrab_pointer();
                self.pointer = false;
            }
        }
    }
}

pub fn run() -> disp::Result<()> {
    let mut disp = disp::Display::connect()?;
    let (sw, _) = disp.screen_size();
    let th = theme::Theme::load();
    let bar = bar::Bar::new(sw, th.clone());
    let bar_s = disp.create_surface(0, 0, sw, bar.height(), "loka")?;
    let isl_s = disp.create_surface(((sw - island::SURF_W) / 2) as i16, 0, island::SURF_W, island::SURF_H, "loka-island")?;
    disp.watch_clipboard(&isl_s)?;
    let _ = disp.watch_screen();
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
        m,
        i3: Wm::new(),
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
    if !app.disp.is_wayland() {
        spawn(&IDLE);
    }
    if let Wm::Niri(n) = &mut app.i3 {
        let (w, h) = app.disp.screen_size();
        n.screen = (w as i64, h as i64);
        app.m.niri = true;
    }
    let mut stats = stats::Stats::new();
    let run = crate::ipc::runtime_dir();
    let watch = watch::Watch::new(&[
        (&home().join(".cache/theme"), watch::THEME, &[]),
        (&home().join(".local/state/rice"), watch::THEME, &[]),
        (&run, watch::REC, &["rice-rec"]),
        (&run.join("loka"), watch::REC, &["record.state"]),
    ])?;
    app.rec_status();
    let start = Instant::now();
    app.load_look();
    app.sync_i3(start);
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
        if let Some(at) = app.i3.retry_due(now)
            && now >= at && app.i3.connect() {
                app.sync_i3(now);
            }
        let frame = if app.m.battery.as_ref().is_some_and(|b| b.present && !b.plugged) { FRAME_BATT } else { FRAME };
        let menu_dirty = app.menu.as_ref().map(|m| m.2).unwrap_or(false);
        if (menu_dirty || app.bar.needs_frame(now) || app.isl.needs_frame(now) || app.walls.needs_frame(now)) && now.duration_since(app.last_frame) >= frame {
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
        if app.bar.needs_frame(now) || app.isl.needs_frame(now) || app.walls.needs_frame(now) {
            deadline = deadline.min(app.last_frame + frame);
        }
        if let Some(at) = app.i3.retry_due(now) {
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
            let ifd = app.i3.fd();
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
            app.isl.set_theme(t);
            app.load_look();
            let h = app.bar.height();
            if h != app.bar_s.height {
                let ns = app.disp.create_surface(0, 0, app.sw, h, "loka")?;
                let old = std::mem::replace(&mut app.bar_s, ns);
                app.disp.destroy(old);
            }
        }
        if i_ready {
            let mut resync = false;
            let events = match &mut app.i3 {
                Wm::I3(i) => i.read_events(),
                Wm::Niri(_) => Vec::new(),
            };
            for (kind, v) in events {
                match kind {
                    i3::EV_WINDOW => {
                        let change = v["change"].as_str().unwrap_or_default();
                        let c = &v["container"];
                        if matches!(change, "new" | "urgent") && (change == "new" || c["urgent"].as_bool() == Some(true))
                            && let Some(id) = c["id"].as_i64() {
                                app.follow_launch(id, now);
                            }
                        if c["focused"].as_bool() == Some(true) && matches!(change, "focus" | "title" | "new" | "fullscreen_mode" | "floating" | "move" | "mark") {
                            app.set_focus(&i3::focus_of(c), now);
                        } else if change == "close" || change == "fullscreen_mode" {
                            resync = true;
                        }
                    }
                    i3::EV_WORKSPACE | i3::EV_OUTPUT => resync = true,
                    _ => {}
                }
            }
            let change = if let Wm::Niri(n) = &mut app.i3 { Some(n.read_events()) } else { None };
            if let Some(c) = change {
                for (id, ws, class, title) in c.opened {
                    if app.launch_until.is_some_and(|t| now < t) {
                        app.launched(id as i64, ws, class, title, now);
                    }
                }
                resync |= c.workspaces || c.focus;
            }
            if resync && app.i3.connected() {
                app.sync_i3(now);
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
                    }
                }
                De::Press(w, x, y, b) if w == bw => {
                    let r = app.bar.click(x, y, b, now);
                    if std::env::var_os("LOKA_DEBUG").is_some() {
                        eprintln!("loka: bar click {x} {y} b{b} -> {r:?}");
                    }
                    match r {
                        Some(bar::Click::I3(cmd)) => app.i3.command(&cmd),
                        Some(bar::Click::Page(p)) => app.toggle_page(p, now),
                        Some(bar::Click::Record) => app.act(Act::Record, now),
                        Some(bar::Click::FocusStop) => app.focus_end(false, now),
                        Some(bar::Click::TrayMenu(key, x)) => {
                            app.menu_x = x;
                            crate::tray::fetch_menu(key, app.hub.waker());
                        }
                        None => {}
                    }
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
                    4 => app.walls.step(-1, now),
                    5 => app.walls.step(1, now),
                    1 => {
                        if let Some(a) = app.walls.press(x, y) {
                            app.walls_act(a, now);
                        }
                    }
                    _ => {}
                },
                De::Key(ks, state) => app.key(ks, state, now),
                De::Screen(w, h) => {
                    if let Wm::Niri(n) = &mut app.i3 {
                        n.screen = (w as i64, h as i64);
                    }
                    if w != app.sw && w > 0 {
                        app.sw = w;
                        app.bar.resize(w);
                        let h = app.bar.height();
                        if let Ok(ns) = app.disp.create_surface(0, 0, w, h, "loka") {
                            let old = std::mem::replace(&mut app.bar_s, ns);
                            app.disp.destroy(old);
                        }
                        app.disp.move_window(&app.isl_s, ((w.saturating_sub(island::SURF_W)) / 2) as i16, 0);
                        app.isl.mark();
                    }
                }
                De::Clipboard(types) => {
                    let class = app.m.win.class.clone();
                    if !app.disp.is_wayland() {
                        drop(std::thread::spawn(move || clip::store(&class)));
                    } else {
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
