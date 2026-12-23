//! What comes in from outside: config changes, `loka msg` commands (ipc), messages from the
//! service threads (apply) and keys.
use super::*;

impl App {
    pub(super) fn config_reload(&mut self) {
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
            apply_term_opacity(new.term_opacity);
        }
    }

    pub(super) fn ipc(&mut self, line: &str, now: Instant) {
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
                let all = theme::WorldId::ALL;
                let cur = all.iter().position(|w| w.name() == self.m.world).unwrap_or(0);
                rice(&["world", all[(cur + 1) % all.len()].name()]);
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

    pub(super) fn apply(&mut self, msg: services::Msg, now: Instant) {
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
                            let desk = home().join(".local/bin/desk");
                            let _ = Command::new(desk).args(["net", "signin", &ssid]).stdout(Stdio::null()).stderr(Stdio::null()).status();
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
                    self.isl.mark();
                    if !art.is_empty() {
                        let w = self.waker();
                        std::thread::spawn(move || {
                            let paths = run_out(&["loka-art", &art, "44:10", "72:14", "26:13"]);
                            w.send(Msg::Art(art, paths));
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

    pub(super) fn key(&mut self, ks: u32, state: u16, now: Instant) {
        if std::env::var_os("LOKA_DEBUG").is_some() {
            eprintln!("loka: key state {state} keysym {ks:#x} page {} grabbed {}", self.isl.page, self.grabbed);
        }
        if self.menu.is_some() {
            self.menu_key(ks);
            return;
        }
        if self.walls.open {
            self.walls_key(ks, now);
            return;
        }
        if self.isl.page == "power" {
            if state & crate::disp::HELD != 0 {
                return;
            }
            if state & 0x4 == 0
                && let Some(id) = crate::wl::keysym_char(ks).and_then(crate::pages::power_key)
            {
                self.act(Act::Power(id), now);
                self.isl.mark();
                return;
            }
        }
        let typing = self.m.pw_for.is_some() || self.isl.page == "clip";
        let ks = match ks {
            0x68 if !typing => 0xff51,
            0x6a if !typing => 0xff54,
            0x6b if !typing => 0xff52,
            0x6c if !typing => 0xff53,
            k => k,
        };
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
            0xff09 | 0xfe20 => {
                self.isl.move_focus(if ks == 0xff09 { 1 } else { -1 });
                self.isl.show_focus(now);
            }
            0xff54 => self.isl.move_dir(0, 1, now),
            0xff52 => self.isl.move_dir(0, -1, now),
            0xff51 | 0xff53 => {
                let d = if ks == 0xff53 { 1.0 } else { -1.0 };
                match self.isl.focused() {
                    Some(h) => match h.act {
                        Act::Slider(sl) => self.slider(sl, 0.05 * d, true),
                        _ => self.isl.move_dir(d as i32, 0, now),
                    },
                    None if self.isl.page == "cal" => self.m.cal_shift += d as i32,
                    None => self.isl.move_dir(d as i32, 0, now),
                }
            }
            0x20 if self.isl.page != "clip" && self.m.pw_for.is_none() => {
                if let Some(h) = self.isl.focused() {
                    self.act(h.act, now);
                }
            }
            _ => {
                if state & 0x4 == 0
                    && let Some(c) = crate::wl::keysym_char(ks)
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
}
