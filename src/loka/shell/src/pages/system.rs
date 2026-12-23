//! Sound, power, battery, the window, the recorder and the settings shortcuts.
use super::*;

pub(super) fn audio(ui: &mut Ui, m: &Model) {
    ui.header("Sound", Some(("\u{f0493}", settings_app("sound"))));
    ui.label("Output");
    let v = m.vol.unwrap_or(crate::services::Volume { level: 0.0, muted: false });
    ui.slider(vol_glyph(v.level, v.muted), Act::MuteOut, v.level, crate::config::max_volume(), Slider::Volume, &if v.muted { "Muted".into() } else { format!("{}%", (v.level * 100.0).round() as i32) });
    if m.sinks.len() > 1 {
        for d in &m.sinks {
            ui.row("\u{f04c3}", &d.label, "", if d.default { "\u{f012c}" } else { "" }, d.default, Act::Sink(d.name.clone()));
        }
    }
    ui.label("Input");
    let mic = m.mic.unwrap_or(crate::services::Volume { level: 0.0, muted: false });
    ui.slider(if mic.muted { "\u{f036d}" } else { "\u{f036c}" }, Act::MuteIn, mic.level, crate::config::max_volume(), Slider::Mic, &if mic.muted { "Muted".into() } else { format!("{}%", (mic.level * 100.0).round() as i32) });
    if m.sources.len() > 1 {
        for d in &m.sources {
            ui.row("\u{f036c}", &d.label, "", if d.default { "\u{f012c}" } else { "" }, d.default, Act::Source(d.name.clone()));
        }
    }
    if !m.streams.is_empty() {
        ui.label("Applications");
        for s in &m.streams {
            let th = ui.th;
            let ts = ui.txt(ui.size - 4.0, 700);
            let title = if s.media.is_empty() || s.media == "Playback" { s.app.clone() } else { format!("{}  ·  {}", s.app, s.media) };
            let cy = ui.y + 8.0;
            let (x, w) = (ui.x, ui.w);
            ui.text_max(&title, &ts, x + 36.0, cy, th.fg, w - 100.0);
            ui.y += 16.0;
            ui.slider(vol_glyph(s.level, s.muted), Act::MuteStream(s.index), s.level, 1.5, Slider::Stream(s.index), &if s.muted { "Muted".into() } else { format!("{}%", (s.level * 100.0).round() as i32) });
        }
    }
}

const POWER: [(&str, &str, &str, char); 5] = [
    ("\u{f033e}", "Lock", "lock", 'l'),
    ("\u{f0904}", "Sleep", "suspend", 's'),
    ("\u{f0343}", "Log out", "logout", 'o'),
    ("\u{f0709}", "Restart", "reboot", 'r'),
    ("\u{f0425}", "Shut down", "poweroff", 'd'),
];

pub fn power_key(c: char) -> Option<&'static str> {
    let c = c.to_ascii_lowercase();
    POWER.iter().find(|p| p.3 == c).map(|p| p.2)
}

pub(super) fn power(ui: &mut Ui, m: &Model) {
    ui.header("Power", None);
    let (x, w) = (ui.x, ui.w);
    let bw = (w - 4.0 * 8.0) / 5.0;
    let bh = 108.0;
    let y = ui.y;
    for (i, (g, label, id, key)) in POWER.into_iter().enumerate() {
        let bx = x + i as f32 * (bw + 8.0);
        let hot = ui.hit(IRect::new(bx as i32, y as i32, bw as i32, bh as i32), Act::Power(id));
        let armed = m.power_arm == id;
        ui.card(bx, y, bw, bh, armed, hot);
        let th = ui.th;
        let cx = bx + bw / 2.0;
        ui.glyph_center(g, 22.0, cx, y + 28.0, if armed { th.crit } else { th.fg });
        let st = ui.txt(ui.size - 5.0, 500);
        ui.text_center(label, &st, cx, y + 56.0, th.fg);
        ui.rect(cx - 11.0, y + 74.0, 22.0, 22.0, 6.0, if armed { th.crit } else { th.fg.alpha(0.10) });
        let ks = ui.txt(ui.size - 5.0, 700);
        ui.text_center(&key.to_ascii_uppercase().to_string(), &ks, cx, y + 85.0, if armed { th.fg_on(th.crit) } else { th.fg });
    }
    ui.y = y + bh + 10.0;
    match POWER.iter().find(|p| p.2 == m.power_arm) {
        Some(p) => ui.note(&format!("{}? Press {} again, or Esc to cancel.", p.1, p.3.to_ascii_uppercase())),
        None => ui.note("Log out, Restart and Shut down ask for a second press."),
    }
}

/// The focused window: what it is, and niri actions on it.
pub(super) fn window(ui: &mut Ui, m: &Model) {
    ui.header("Window", None);
    let f = &m.win;
    if f.window == 0 {
        ui.empty("\u{f05af}", "No window", "Focus a window, then open this page.");
        return;
    }
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let y = ui.y;
    ui.card(x, y, w, 92.0, false, false);
    let cs = ui.txt(ui.size - 6.0, 700).tracking(0.6);
    ui.text_max(&f.class.to_uppercase(), &cs, x + 14.0, y + 18.0, th.muted, w - 28.0);
    let ts = ui.txt(ui.size - 2.0, 700);
    ui.text_max(&f.title, &ts, x + 14.0, y + 42.0, th.fg, w - 28.0);
    let ss = ui.txt(ui.size - 5.0, 400);
    let (rx, ry, rw, rh) = f.rect;
    let state = [(f.floating, "floating"), (f.fullscreen, "fullscreen")]
        .iter().filter(|s| s.0).map(|s| s.1).collect::<Vec<_>>().join(" · ");
    let info = format!("{rw}×{rh} at {rx},{ry} · id {}{}{}", f.window, if state.is_empty() { "" } else { " · " }, state);
    ui.text_max(&info, &ss, x + 14.0, y + 68.0, th.muted, w - 28.0);
    ui.y = y + 102.0;
    let id = f.window.to_string();
    let cmd = |c: &str| {
        let a = match c {
            "floating toggle" => "toggle-window-floating",
            "fullscreen toggle" => "fullscreen-window",
            _ => "close-window",
        };
        Act::Exec(["niri", "msg", "action", a, "--id", &id].map(String::from).to_vec())
    };
    let items = [
        ("\u{f0272}", "Float", f.floating, "floating toggle"),
        ("\u{f0293}", "Fullscreen", f.fullscreen, "fullscreen toggle"),
        ("\u{f0156}", "Close", false, "kill"),
    ];
    let n = items.len() as f32;
    let bw = (w - 10.0 * (n - 1.0)) / n;
    let y = ui.y;
    for (i, (g, label, on, c)) in items.into_iter().enumerate() {
        ui.button(x + i as f32 * (bw + 10.0), y, bw, 40.0, g, label, on, cmd(c));
    }
    ui.y = y + 50.0;
    ui.note("Click the window title in the bar to open this page.");
}

pub(super) fn record(ui: &mut Ui, m: &Model) {
    ui.header("Screen recording", Some(("\u{f024b}", Act::Exec(vec!["xdg-open".into(), format!("{}/Videos", std::env::var("HOME").unwrap_or_default())]))));
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let y = ui.y;
    let (label, sub) = match m.rec {
        Some(r) => {
            let s = r.elapsed();
            (format!("{:02}:{:02}", s / 60, s % 60), if r.paused { "Paused" } else { "Recording" })
        }
        None => ("00:00".to_owned(), "Ready to record"),
    };
    ui.rect(x + 2.0, y + 8.0, 14.0, 14.0, 7.0, if m.rec.is_some_and(|r| !r.paused) { th.crit } else { th.fg.alpha(0.2) });
    dot::draw(ui.pm, &label, 26.0, x + 26.0, y + 2.0, th.fg);
    let ss = ui.txt(ui.size - 3.0, 500);
    ui.text(sub, &ss, x + 26.0 + dot::width(&label, 26.0) + 16.0, y + 14.0, th.muted);
    ui.y = y + 44.0;
    if m.rec.is_none() {
        ui.toggle("System audio", "\u{f057e}", m.rec_sys, Act::RecSys);
        ui.toggle("Microphone", "\u{f036c}", m.rec_mic, Act::RecMic);
        if m.rec_mic && m.sources.len() > 1 {
            for d in &m.sources {
                let on = if m.rec_mic_dev.is_empty() { d.default } else { m.rec_mic_dev == d.name };
                ui.row("\u{f036c}", &d.label, "", if on { "\u{f012c}" } else { "" }, on, Act::RecMicDev(d.name.clone()));
            }
        }
        let y = ui.y + 4.0;
        ui.button(x, y, w, 40.0, "\u{f044a}", "Start recording", true, Act::Record);
        ui.y = y + 50.0;
        ui.note("Saves to ~/Videos · whole screen at 60 fps");
    } else {
        let y = ui.y + 4.0;
        let bw = (w - 10.0) / 2.0;
        let paused = m.rec.is_some_and(|r| r.paused);
        ui.button(x, y, bw, 40.0, if paused { "\u{f040a}" } else { "\u{f03e4}" }, if paused { "Resume" } else { "Pause" }, false, Act::RecPause);
        ui.button(x + bw + 10.0, y, bw, 40.0, "\u{f04db}", "Finish", true, Act::Record);
        ui.y = y + 50.0;
    }
}

pub(super) fn settings(ui: &mut Ui, m: &Model) {
    ui.header("Settings", Some(("\u{f0493}", settings_app("appearance"))));
    let (x, w) = (ui.x, ui.w);
    ui.label("World");
    let y = ui.y;
    let all = crate::theme::WorldId::ALL;
    let cols = all.len() as f32;
    let bw = (w - 10.0 * (cols - 1.0)) / cols;
    for (i, (id, name)) in all.into_iter().map(|w| (w.name(), w.title())).enumerate() {
        ui.button(x + i as f32 * (bw + 10.0), y, bw, 36.0, "", name, m.world == id, Act::Cmd(format!("world {id}")));
    }
    ui.y = y + 46.0;
    ui.label("Wallpaper");
    let y = ui.y;
    let bw2 = (w - 10.0) / 2.0;
    ui.button(x, y, bw2, 36.0, "\u{f02e9}", "Wallpapers…", false, Act::Cmd("worldwalls".into()));
    ui.button(x + bw2 + 10.0, y, bw2, 36.0, "\u{f03d8}", "Night / paper", false, Act::Exec(vec!["rice".into(), "mode".into(), "next".into()]));
    ui.y = y + 46.0;
    ui.label("More in Settings");
    let y = ui.y;
    let bw4 = (w - 30.0) / 4.0;
    for (i, (g, l, pane)) in [
        ("\u{f0379}", "Displays", "displays"),
        ("\u{f030c}", "Keyboard", "keyboard"),
        ("\u{f0aab}", "Trackpad", "trackpad"),
        ("\u{f0493}", "All…", "about"),
    ].into_iter().enumerate() {
        ui.button(x + i as f32 * (bw4 + 10.0), y, bw4, 36.0, g, l, false, settings_app(pane));
    }
    ui.y = y + 46.0;
    ui.label("Terminal");
    let y = ui.y;
    let st = ui.txt(ui.size - 4.0, 500);
    let th = ui.th;
    ui.text("Background opacity", &st, x + 4.0, y + 18.0, th.muted);
    let ow = (w - 150.0 - 20.0) / 3.0;
    for (i, n) in [80u8, 90, 100].into_iter().enumerate() {
        ui.button(x + 150.0 + i as f32 * (ow + 10.0), y, ow, 34.0, "", &format!("{n}%"), m.cfg.term_opacity == n, Act::TermOpacity(n));
    }
    ui.y = y + 44.0;
    ui.label("Clock");
    ui.toggle("24-hour clock", "\u{f0954}", m.cfg.clock24, Act::Clock24);
    ui.toggle("Show seconds", "\u{f051f}", m.cfg.seconds, Act::Seconds);
    ui.label("Notifications");
    ui.toggle("Do not disturb", "\u{f009b}", m.dnd, Act::Dnd);
    let y = ui.y;
    let st = ui.txt(ui.size - 4.0, 500);
    let th = ui.th;
    ui.text("Show toasts for", &st, x + 4.0, y + 18.0, th.muted);
    let bw = (w - 150.0 - 20.0) / 3.0;
    for (i, n) in [3u64, 5, 8].into_iter().enumerate() {
        ui.button(x + 150.0 + i as f32 * (bw + 10.0), y, bw, 34.0, "", &format!("{n} s"), m.cfg.toast_secs == n, Act::ToastSecs(n));
    }
    ui.y = y + 44.0;
    ui.label("System");
    ui.toggle("Sound effects", "\u{f057e}", m.cfg.sounds, Act::Sounds);
    ui.toggle("Coffee mode", "\u{f0176}", m.coffee, Act::Coffee);
    ui.toggle("Game mode", "\u{f0297}", m.game, Act::GameMode);
    ui.toggle(&format!("Night light {:02}:00–{:02}:00", m.cfg.night_from, m.cfg.night_to), "\u{f0594}", m.cfg.night_light, Act::NightLight);
}

pub(super) fn dur(secs: i64) -> String {
    let m = (secs / 60).max(0);
    if m >= 60 { format!("{}h {:02}m", m / 60, m % 60) } else { format!("{m} min") }
}

pub(super) fn battery(ui: &mut Ui, m: &Model) {
    ui.header("Battery", Some(("\u{f0425}", Act::Page("power"))));
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let Some(b) = &m.battery else {
        ui.empty("\u{f0091}", "No battery", "This machine runs on mains power.");
        return;
    };
    let none = crate::model::BatDetails::default();
    let d = m.batdet.as_ref().unwrap_or(&none);
    let y = ui.y;
    let big = 30.0;
    let pct = format!("{}%", b.pct);
    dot::draw(ui.pm, &pct, big, x + 4.0, y + 2.0, th.fg);
    let status = if b.charging {
        if d.to_full > 0 { format!("Charging · full in {}", dur(d.to_full)) } else { "Charging".into() }
    } else if b.plugged {
        "Plugged in".into()
    } else if d.to_empty > 0 {
        format!("On battery · {} left", dur(d.to_empty))
    } else {
        "On battery".into()
    };
    let ss = ui.txt(ui.size - 3.0, 500);
    ui.text(&status, &ss, x + dot::width(&pct, big) + 18.0, y + 16.0, th.fg);
    ui.y = y + 48.0;
    let y = ui.y;
    let cw = (w - 20.0) / 3.0;
    let health = if d.design > 0.0 { (d.capacity / d.design * 100.0).round() as i32 } else { -1 };
    let stats = [
        ("Capacity", if d.capacity > 0.0 { format!("{:.1} Wh", d.capacity) } else { "—".into() }),
        ("Health", if health >= 0 { format!("{health}%") } else { "—".into() }),
        (if b.charging { "Charge rate" } else { "Draw" }, if d.rate > 0.05 { format!("{:.1} W", d.rate) } else { "—".into() }),
    ];
    for (i, (label, val)) in stats.iter().enumerate() {
        let cx = x + i as f32 * (cw + 10.0);
        ui.card(cx, y, cw, 58.0, false, false);
        let ls = ui.txt(ui.size - 6.0, 600).tracking(0.6);
        ui.text(&label.to_uppercase(), &ls, cx + 12.0, y + 17.0, th.muted);
        let vs = ui.txt(ui.size - 1.0, 700);
        ui.text(val, &vs, cx + 12.0, y + 39.0, if *label == "Health" && (0..50).contains(&health) { th.crit } else { th.fg });
    }
    ui.y = y + 68.0;
    ui.label("Last 24 hours");
    let y = ui.y;
    let gh = 110.0;
    ui.card(x, y, w, gh, false, false);
    let (gx, gy, gw, gh2) = (x + 12.0, y + 12.0, w - 24.0, gh - 24.0);
    for frac in [0.0f32, 0.5, 1.0] {
        ui.rect(gx, gy + gh2 * (1.0 - frac), gw, 1.0, 0.0, th.fg.alpha(0.07));
    }
    if d.history.len() >= 2 {
        let t1 = d.history.last().map(|h| h.0).unwrap_or(0) as f32;
        let t0 = t1 - 86400.0;
        let mut pb = tiny_skia::PathBuilder::new();
        let mut first = true;
        for (t, v) in d.history.iter().filter(|h| h.0 as f32 >= t0) {
            let px = gx + (*t as f32 - t0) / 86400.0 * gw;
            let py = gy + gh2 * (1.0 - v / 100.0);
            if first {
                pb.move_to(px, py);
                first = false;
            } else {
                pb.line_to(px, py);
            }
        }
        if let Some(path) = pb.finish() {
            let st = tiny_skia::Stroke { width: 2.0, line_join: tiny_skia::LineJoin::Round, ..tiny_skia::Stroke::default() };
            ui.pm.stroke_path(&path, &crate::canvas::paint(th.on), &st, tiny_skia::Transform::identity(), None);
        }
    } else {
        let ns = ui.txt(ui.size - 4.0, 400);
        ui.text("No history yet.", &ns, gx, gy + gh2 / 2.0, th.muted);
    }
    ui.y = y + gh + 10.0;
    let y = ui.y;
    let segw = (w - 20.0) / 3.0;
    for (i, (id, g, label)) in [("power-saver", "\u{f032a}", "Saver"), ("balanced", "\u{f0e2e}", "Balanced"), ("performance", "\u{f04c5}", "Fast")].into_iter().enumerate() {
        ui.button(x + i as f32 * (segw + 10.0), y, segw, 36.0, g, label, m.profile == id, Act::Profile(id));
    }
    ui.y = y + 46.0;
    if d.cycles > 0 {
        ui.note(&format!("{} charge cycles.", d.cycles));
    }
}
