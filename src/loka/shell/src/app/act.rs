//! What the user asks for: a click on the bar or a page (act), sliders, pages, the focus timer
//! and the recorder.
use super::*;

impl App {
    pub(super) fn act(&mut self, a: Act, now: Instant) {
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
                } else if std::env::var_os("LOKA_DEBUG").is_some() {
                    eprintln!("loka: no command {c:?}");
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
                if let Some((mimes, data)) = clip::payload(id) {
                    self.disp.set_clipboard(&mimes, data);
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
                if let Some((dnd, profile)) = self.game_prev.take() {
                    self.m.game = false;
                    self.m.dnd = dnd;
                    self.sync_quiet();
                    crate::sound::toggle(false);
                    let p: &'static str = match profile.as_str() { "power-saver" => "power-saver", "performance" => "performance", _ => "balanced" };
                    services::set_profile(p);
                    self.m.profile = p.to_owned();
                    self.isl.show(island::Toast::plain("\u{f0297}", "Game mode", "Off", None, now + Duration::from_millis(1800)), now);
                } else {
                    crate::sound::toggle(true);
                    self.game_prev = Some((self.m.dnd, self.m.profile.clone()));
                    self.m.game = true;
                    self.m.dnd = true;
                    services::set_profile("performance");
                    self.m.profile = "performance".into();
                    self.isl.show(island::Toast::plain("\u{f0297}", "Game mode", "On: notifications held, fast power", None, now + Duration::from_millis(2200)), now);
                }
            }
            Act::NightLight => {
                self.m.cfg.night_light = !self.m.cfg.night_light;
                self.m.cfg.save();
                crate::sound::toggle(self.m.cfg.night_light);
                self.night_light();
            }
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
                        "lock" => spawn(&[&home().join(".local/bin/desk").to_string_lossy(), "lock"]),
                        "suspend" => spawn(&["systemctl", "suspend"]),
                        "logout" => self.wm.act(crate::niri::Action::Quit),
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
    pub(super) fn sync_quiet(&self) {
        use std::sync::atomic::Ordering::Relaxed;
        crate::sound::DND.store(self.m.dnd, Relaxed);
        crate::sound::GAME.store(self.m.game, Relaxed);
    }

    pub(super) fn rec_cmd(&mut self, args: Vec<String>) {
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

    pub(super) fn slider(&mut self, s: Slider, v: f32, step: bool) {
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

    pub(super) fn toggle_page(&mut self, page: &'static str, now: Instant) {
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
    pub(super) fn focus_end(&mut self, finished: bool, now: Instant) {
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

    pub(super) fn focus_tick(&mut self, now: Instant) {
        if let Some((end, total, _)) = self.focus {
            if now >= end {
                self.focus_end(true, now);
            } else {
                let left = end.saturating_duration_since(now);
                self.bar.set_session(Some((left.as_secs() as i64 + 1, left.as_secs_f32() / total.as_secs_f32())));
            }
        }
    }
}
