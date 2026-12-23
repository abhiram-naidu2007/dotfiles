//! The control centre's first page: the tiles.
use super::*;

pub(super) fn main(ui: &mut Ui, m: &Model) {
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let y0 = ui.y;
    let big = 26.0;
    dot::draw(ui.pm, &m.clock, big, x + 2.0, y0 + 4.0, th.fg);
    let cw = dot::width(&m.clock, big);
    let ds = ui.txt(ui.size - 3.0, 500);
    ui.text(&m.date, &ds, x + cw + 16.0, y0 + 12.0, th.fg);
    let ls = ui.txt(ui.size - 5.0, 400);
    ui.hit(IRect::new((x + cw + 12.0) as i32, (y0 + 18.0) as i32, 96, 24), Act::Page("cal"));
    let c = ui.hv(th.on, th.muted);
    ui.text("Calendar", &ls, x + cw + 16.0, y0 + 29.0, c);
    let bx = x + w - 3.0 * 36.0;
    for (i, (g, act)) in [("\u{f009a}", Act::Page("notif")), ("\u{f014c}", Act::Page("clip")), ("\u{f0493}", Act::Page("settings"))].into_iter().enumerate() {
        let bxi = bx + i as f32 * 36.0;
        ui.hit(IRect::new(bxi as i32, (y0 + 4.0) as i32, 32, 32), act);
        let c = ui.hv(th.hover, th.fg.alpha(0.06));
        ui.rect(bxi, y0 + 4.0, 32.0, 32.0, 16.0, c);
        ui.glyph_center(g, 15.0, bxi + 16.0, y0 + 20.0, th.fg);
        if i == 0 && !m.notifs.is_empty() {
            ui.rect(bxi + 22.0, y0 + 4.0, 10.0, 10.0, 5.0, th.on);
        }
    }
    ui.y = y0 + 48.0;

    let half = (w - 10.0) / 2.0;
    let y = ui.y;
    let (wg, wt, ws, won) = match &m.wifi {
        Some(wf) => (
            wifi_glyph(wf.enabled, &wf.ssid, wf.strength),
            if wf.ssid.is_empty() { "Wi-Fi".to_owned() } else { wf.ssid.clone() },
            if !wf.enabled { "Off".to_owned() } else if wf.ssid.is_empty() { "Not connected".to_owned() } else { format!("{}%", wf.strength) },
            wf.enabled,
        ),
        None => ("\u{f092e}", "Wi-Fi".to_owned(), "Unavailable".to_owned(), false),
    };
    tile(ui, x, y, half, wg, &wt, &ws, won, Act::Page("wifi"), Act::WifiToggle);
    let (bg, bt_t, bt_s, bon) = match &m.bt {
        Some(b) => (
            if !b.powered { "\u{f00b2}" } else if b.connected.is_empty() { "\u{f00af}" } else { "\u{f00b1}" },
            if b.connected.is_empty() { "Bluetooth".to_owned() } else { b.connected.clone() },
            if !b.powered { "Off".to_owned() } else if b.connected.is_empty() { "No devices".to_owned() }
                else if b.battery >= 0 { format!("Connected · {}%", b.battery) } else { "Connected".to_owned() },
            b.powered,
        ),
        None => ("\u{f00b2}", "Bluetooth".to_owned(), "Unavailable".to_owned(), false),
    };
    tile(ui, x + half + 10.0, y, half, bg, &bt_t, &bt_s, bon, Act::Page("bt"), Act::BtToggle);
    ui.y = y + 70.0;

    let v = m.vol.unwrap_or(crate::services::Volume { level: 0.0, muted: false });
    let cy = ui.y;
    let vt = if v.muted { "Muted".to_owned() } else { format!("{}%", (v.level * 100.0).round() as i32) };
    ui.slider(vol_glyph(v.level, v.muted), Act::MuteOut, v.level, crate::config::max_volume(), Slider::Volume, &vt);
    ui.hit(IRect::new((x + w - 46.0) as i32, cy as i32, 46, 34), Act::Page("audio"));
    ui.slider("\u{f00df}", Act::None, m.bright, 1.0, Slider::Bright, &format!("{}%", (m.bright * 100.0).round() as i32));
    ui.space(4.0);

    media_card(ui, m);

    let y = ui.y;
    let rec_label = match m.rec {
        Some(r) => {
            let secs = r.elapsed();
            format!("{:02}:{:02}{}", secs / 60, secs % 60, if r.paused { "  paused" } else { "" })
        }
        None => "Record".to_owned(),
    };
    let hot = ui.hit(IRect::new(x as i32, y as i32, half as i32, 54), Act::Page("record"));
    ui.card(x, y, half, 54.0, m.rec.is_some(), hot);
    ui.rect(x + 14.0, y + 17.0, 20.0, 20.0, 10.0, if m.rec.is_some() { th.crit } else { th.fg.alpha(0.14) });
    ui.glyph_center(if m.rec.is_some() { "\u{f04db}" } else { "\u{f044a}" }, 11.0, x + 24.0, y + 27.0, if m.rec.is_some() { th.fg_on(th.crit) } else { th.fg });
    let rs = ui.txt(ui.size - 3.0, 600);
    ui.text(&rec_label, &rs, x + 44.0, y + 27.0, th.fg);

    let bx = x + half + 10.0;
    let hot = ui.hit(IRect::new(bx as i32, y as i32, half as i32, 54), Act::Page("battery"));
    ui.card(bx, y, half, 54.0, false, hot);
    if let Some(b) = &m.battery {
        let g = if b.charging { "\u{f0084}" } else {
            ["\u{f008e}", "\u{f007a}", "\u{f007b}", "\u{f007c}", "\u{f007d}", "\u{f007e}", "\u{f007f}", "\u{f0080}", "\u{f0081}", "\u{f0082}", "\u{f0079}"][(b.pct / 10).clamp(0, 10) as usize]
        };
        ui.glyph(g, 18.0, bx + 14.0, y + 27.0, if b.pct <= 20 && !b.charging { th.crit } else { th.fg });
        ui.text(&format!("{}%", b.pct), &rs, bx + 40.0, y + 20.0, th.fg);
        let ss = ui.txt(ui.size - 5.0, 400);
        ui.text(if b.charging { "Charging" } else if b.plugged { "Plugged in" } else { "On battery" }, &ss, bx + 40.0, y + 37.0, th.muted);
    } else {
        ui.glyph("\u{f0425}", 16.0, bx + 14.0, y + 27.0, th.fg);
        ui.text("Power", &rs, bx + 40.0, y + 27.0, th.fg);
    }
    ui.y = y + 64.0;

    let y = ui.y;
    let segw = (w - 20.0) / 3.0;
    for (i, (id, g, label)) in [("power-saver", "\u{f032a}", "Saver"), ("balanced", "\u{f0e2e}", "Balanced"), ("performance", "\u{f04c5}", "Fast")].into_iter().enumerate() {
        let sx = x + i as f32 * (segw + 10.0);
        ui.button(sx, y, segw, 36.0, g, label, m.profile == id, Act::Profile(id));
    }
    ui.y = y + 46.0;
    let load: Vec<String> = [("CPU", m.stats[0]), ("Memory", m.stats[1]), ("Graphics", m.stats[2])]
        .iter().filter(|s| s.1 >= 0).map(|s| format!("{} {}%", s.0, s.1)).collect();
    if !load.is_empty() {
        ui.note(&load.join("   ·   "));
        ui.space(4.0);
    }
    wall_card(ui, m);
    let items: Vec<&crate::tray::TrayItem> = m.tray.iter().filter(|t| t.icon.is_some()).collect();
    if !items.is_empty() {
        let y = ui.y + 2.0;
        let ls = ui.txt(ui.size - 5.0, 700).tracking(1.0);
        ui.text("TRAY", &ls, x + 2.0, y + 16.0, th.muted);
        let mut bx = x + 52.0;
        for it in items {
            ui.hit(IRect::new(bx as i32, y as i32, 32, 32), Act::TrayOpen(it.key.clone(), (bx + 16.0) as i32));
            let c = ui.hv(th.hover, th.fg.alpha(0.06));
            ui.rect(bx, y, 32.0, 32.0, 10.0, c);
            if let Some(icon) = &it.icon {
                ui.pm.draw_pixmap((bx + 8.0) as i32, (y + 8.0) as i32, icon.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            bx += 40.0;
        }
        ui.y = y + 40.0;
    }
}

pub(super) fn media_card(ui: &mut Ui, m: &Model) {
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    if let Some(md) = &m.media {
        let y = ui.y;
        let now_us = {
            let extra = if md.playing { md.at.map(|a| a.elapsed().as_micros() as i64).unwrap_or(0) } else { 0 };
            if md.length_us > 0 { (md.position_us + extra).min(md.length_us) } else { md.position_us + extra }
        };
        let li = crate::lyrics::at(&m.lyrics, now_us / 1000);
        let has_lyrics = !m.lyrics.is_empty();
        let base = 100.0;
        let h = if has_lyrics { base + 50.0 } else { base };
        ui.card(x, y, w, h, false, false);
        let art = 72.0;
        if let Some(a) = &m.art_big {
            ui.pm.draw_pixmap((x + 12.0) as i32, (y + 12.0) as i32, a.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        } else {
            ui.rect(x + 12.0, y + 12.0, art, art, 14.0, th.fg.alpha(0.08));
            ui.glyph_center("\u{f075a}", 22.0, x + 12.0 + art / 2.0, y + 12.0 + art / 2.0, th.muted);
        }
        let tx = x + 12.0 + art + 14.0;
        let ts = ui.txt(ui.size - 2.0, 700);
        let ss = ui.txt(ui.size - 5.0, 400);
        let tw = x + w - 124.0 - tx;
        ui.text_max(&crate::lyrics::clean_title(&md.title), &ts, tx, y + 26.0, th.fg, tw);
        ui.text_max(&md.artist, &ss, tx, y + 46.0, th.muted, tw);
        let cx = x + w - 118.0;
        for (i, (g, a)) in [("\u{f04ae}", "prev"), (if md.playing { "\u{f03e4}" } else { "\u{f040a}" }, "play"), ("\u{f04ad}", "next")].into_iter().enumerate() {
            let bx = cx + i as f32 * 36.0;
            ui.hit(IRect::new(bx as i32, (y + 18.0) as i32, 32, 32), Act::Media(a));
            let main = a == "play";
            let c = if main { th.fg } else { th.hover.alpha(ui.k) };
            ui.rect(bx, y + 18.0, 32.0, 32.0, 16.0, c);
            ui.glyph_center(g, 15.0, bx + 16.0, y + 34.0, if main { th.bg } else { th.fg });
        }
        let pos = if md.length_us > 0 { (now_us as f32 / md.length_us as f32).clamp(0.0, 1.0) } else { 0.0 };
        let (bx, bw, by) = (tx, x + w - 16.0 - tx, y + 66.0);
        if md.length_us > 0 {
            let act = Act::Slider(Slider::Seek);
            let key = crate::ui::key_of(&act);
            let hot = ui.hover == key;
            ui.hits.push(crate::ui::Hit { rect: IRect::new((bx - 6.0) as i32, (by - 8.0) as i32, (bw + 12.0) as i32, 20), act, key, track: Some((bx, bw, 1.0)) });
            let th_h = if hot { 6.0 } else { 4.0 };
            ui.rect(bx, by - th_h / 2.0, bw, th_h, th_h / 2.0, th.fg.alpha(0.12));
            ui.rect(bx, by - th_h / 2.0, (bw * pos).max(th_h), th_h, th_h / 2.0, th.on);
            if hot {
                ui.rect(bx + bw * pos - 6.0, by - 6.0, 12.0, 12.0, 6.0, th.fg);
            }
            let ms = ui.txt(ui.size - 6.0, 400).tnum(true);
            let fmt = |us: i64| { let s = (us / 1_000_000).max(0); format!("{}:{:02}", s / 60, s % 60) };
            ui.text(&fmt(now_us), &ms, bx, by + 16.0, th.muted);
            ui.text_right(&format!("-{}", fmt(md.length_us - now_us)), &ms, bx + bw, by + 16.0, th.muted);
        }
        if has_lyrics {
            let ly = y + base;
            ui.rect(x + 16.0, ly - 4.0, w - 32.0, 1.0, 0.0, th.fg.alpha(0.08));
            let cur = li.map(|i| m.lyrics[i].1.as_str()).filter(|s| !s.trim().is_empty()).unwrap_or("\u{266a}");
            let next = m.lyrics.get(li.map_or(0, |i| i + 1)).map(|l| l.1.as_str()).unwrap_or("");
            let ls = ui.txt(ui.size - 2.0, 600);
            let ns = ui.txt(ui.size - 4.0, 400);
            ui.text_max(cur, &ls, x + 16.0, ly + 16.0, th.fg, w - 32.0);
            ui.text_max(next, &ns, x + 16.0, ly + 36.0, th.muted.alpha(0.7), w - 32.0);
        }
        ui.y = y + h + 8.0;
    }
}
