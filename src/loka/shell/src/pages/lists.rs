//! Pages that are lists: the calendar, notifications, the clipboard and the world's wallpapers.
use super::*;

pub(super) fn today(ui: &mut Ui, m: &Model) {
    let today = Local::now().date_naive();
    let mut y0 = today.year();
    let mut mo = today.month() as i32 + m.cal_shift;
    while mo < 1 {
        mo += 12;
        y0 -= 1;
    }
    while mo > 12 {
        mo -= 12;
        y0 += 1;
    }
    let first = NaiveDate::from_ymd_opt(y0, mo as u32, 1).unwrap_or(today);
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let y = ui.y;
    ui.header(&today.format("%A, %-d %B").to_string(), None);
    let big = 24.0;
    dot::draw(ui.pm, &m.clock, big, x + w - dot::width(&m.clock, big), y + (30.0 - dot::height(big)) / 2.0, th.fg);

    let y = ui.y;
    let ts = ui.txt(ui.size - 3.0, 700);
    ui.text(&format!("{} {}", first.format("%B"), y0), &ts, x + 4.0, y + 15.0, if m.cal_shift == 0 { th.fg } else { th.on });
    for (g, d, right) in [("\u{f0141}", -1, 64.0), ("\u{f0142}", 1, 30.0)] {
        ui.hit(IRect::new((x + w - right) as i32, y as i32, 30, 30), Act::CalShift(d));
        let c = ui.hv(th.on, th.fg);
        ui.glyph_center(g, 14.0, x + w - right + 15.0, y + 15.0, c);
    }
    ui.y = y + 36.0;
    let cw = w / 7.0;
    let hs = ui.txt(ui.size - 5.0, 700);
    for (i, d) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].iter().enumerate() {
        ui.text_center(d, &hs, x + cw * (i as f32 + 0.5), ui.y + 8.0, th.muted);
    }
    ui.y += 24.0;
    let lead = first.weekday().num_days_from_monday() as i32;
    let days = {
        let next = if mo == 12 { NaiveDate::from_ymd_opt(y0 + 1, 1, 1) } else { NaiveDate::from_ymd_opt(y0, mo as u32 + 1, 1) };
        next.map(|n| (n - first).num_days() as i32).unwrap_or(30)
    };
    let ds = ui.txt(ui.size - 3.0, 500);
    let rows = (lead + days + 6) / 7;
    for r in 0..rows {
        for c in 0..7 {
            let d = r * 7 + c - lead + 1;
            if d < 1 || d > days {
                continue;
            }
            let cx = x + cw * (c as f32 + 0.5);
            let cy = ui.y + r as f32 * 32.0 + 14.0;
            let is_today = m.cal_shift == 0 && d == today.day() as i32;
            if is_today {
                ui.rect(cx - 14.0, cy - 14.0, 28.0, 28.0, 14.0, th.on);
            }
            ui.text_center(&d.to_string(), &ds, cx, cy, if is_today { th.fg_on(th.on) } else if c >= 5 { th.muted } else { th.fg });
        }
    }
    ui.y += rows as f32 * 32.0 + 8.0;
    if m.cal_shift != 0 {
        let y = ui.y;
        ui.button(x, y, w, 32.0, "\u{f00f0}", "Today", false, Act::CalShift(0));
        ui.y = y + 40.0;
    }
    media_card(ui, m);
    let all = m.notifs.len();
    if all == 0 {
        return;
    }
    ui.label("Notifications");
    for n in m.notifs.iter().rev().take(3) {
        notif_card(ui, n);
    }
    if all > 3 {
        let y = ui.y;
        ui.button(x, y, w, 32.0, "\u{f009a}", &format!("{} more", all - 3), false, Act::Page("notif"));
        ui.y = y + 40.0;
    }
}

pub(super) fn notifications(ui: &mut Ui, m: &Model) {
    ui.header("Notifications", Some(("\u{f0b89}", Act::NotifClear)));
    ui.toggle("Do not disturb", "\u{f009b}", m.dnd, Act::Dnd);
    if m.notifs.is_empty() {
        ui.empty("\u{f009c}", "All caught up", "New notifications show here.");
        return;
    }
    let th = ui.th;
    // grouped by app, the app with the newest notification first; three per app, then a count
    let mut apps: Vec<&str> = Vec::new();
    for n in m.notifs.iter().rev() {
        if !apps.contains(&n.app.as_str()) {
            apps.push(&n.app);
        }
    }
    let mut shown = 0;
    for app in apps {
        if shown >= 40 {
            break;
        }
        let all: Vec<&crate::model::Notif> = m.notifs.iter().rev().filter(|n| n.app == app).collect();
        for n in all.iter().take(3) {
            notif_card(ui, n);
            shown += 1;
        }
        if all.len() > 3 {
            let st = ui.txt(ui.size - 5.0, 500);
            ui.text(&format!("+{} more from {}", all.len() - 3, app), &st, ui.x + 12.0, ui.y + 4.0, th.muted);
            ui.y += 22.0;
        }
    }
}

pub(super) fn notif_card(ui: &mut Ui, n: &crate::model::Notif) {
    let th = ui.th;
    {
        let (x, w) = (ui.x, ui.w);
        let y = ui.y;
        let body_lines = if n.body.is_empty() { 0.0 } else { 1.0 };
        let acts: Vec<(String, String)> = n.actions.iter().filter(|(k, _)| k != "default").cloned().collect();
        let h = 46.0 + body_lines * 18.0 + if acts.is_empty() { 0.0 } else { 38.0 };
        ui.card(x, y, w, h, n.critical, false);
        let as_ = ui.txt(ui.size - 6.0, 700).tracking(0.6);
        ui.text_max(&n.app.to_uppercase(), &as_, x + 12.0, y + 14.0, th.muted, w - 110.0);
        let ts = ui.txt(ui.size - 6.0, 400);
        ui.text_right(&age(n, chrono::Local::now().timestamp()), &ts, x + w - 42.0, y + 14.0, th.muted);
        ui.hit(IRect::new((x + w - 36.0) as i32, y as i32, 34, 30), Act::NotifDismiss(n.id));
        let c = ui.hv(th.crit, th.muted);
        ui.glyph_center("\u{f0156}", 12.0, x + w - 19.0, y + 15.0, c);
        let ss = ui.txt(ui.size - 3.0, 700);
        ui.text_max(&n.summary, &ss, x + 12.0, y + 33.0, th.fg, w - 24.0);
        if !n.body.is_empty() {
            let bs = ui.txt(ui.size - 4.0, 400);
            ui.text_max(&n.body.replace('\n', " "), &bs, x + 12.0, y + 52.0, th.muted, w - 24.0);
        }
        if !acts.is_empty() {
            let by = y + h - 38.0;
            let bw = ((w - 24.0) - 8.0 * (acts.len() as f32 - 1.0)) / acts.len() as f32;
            for (i, (k, label)) in acts.iter().enumerate() {
                ui.button(x + 12.0 + i as f32 * (bw + 8.0), by, bw, 30.0, "", label, false, Act::NotifAction(n.id, k.clone()));
            }
        }
        ui.y = y + h + 8.0;
    }
}

pub(super) fn clipboard(ui: &mut Ui, m: &Model) {
    ui.header("Clipboard", Some(("\u{f0b89}", Act::ClipClear)));
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let y = ui.y;
    ui.card(x, y, w, 38.0, !m.clip_query.is_empty(), false);
    ui.glyph("\u{f0349}", 14.0, x + 12.0, y + 19.0, th.muted);
    let st = ui.txt(ui.size - 3.0, 500);
    if m.clip_query.is_empty() {
        ui.text("Type to search", &st, x + 38.0, y + 19.0, th.muted);
    } else {
        ui.text_max(&m.clip_query, &st, x + 38.0, y + 19.0, th.fg, w - 50.0);
    }
    ui.y = y + 46.0;
    let q = m.clip_query.to_lowercase();
    let items: Vec<&crate::clip::Item> = m.clip.iter().filter(|i| q.is_empty() || i.text.to_lowercase().contains(&q)).take(40).collect();
    if items.is_empty() {
        if m.clip.is_empty() {
            ui.empty("\u{f014c}", "Clipboard is empty", "Copied text and images show here.");
        } else {
            ui.empty("\u{f0349}", "Nothing found", "Try another search.");
        }
        return;
    }
    for &crate::clip::Item { id, ref text, ref image, pinned, kind } in items {
        let start = ui.y;
        if image.is_some() {
            let h = 60.0;
            let hot = ui.hit(IRect::new(x as i32, start as i32, w as i32, h as i32), Act::ClipCopy(id));
            if hot {
                let c = th.hover.alpha(ui.k);
                ui.rect(x, start, w, h, 12.0, c);
            }
            if let Some(t) = m.clip_thumbs.get(&id) {
                // fit inside 64×52, so a tall picture never runs into the next row
                let k = (52.0 / t.height() as f32).min(64.0 / t.width() as f32).min(1.0);
                let (tw, th2) = (t.width() as f32 * k, t.height() as f32 * k);
                let paint = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..PixmapPaint::default() };
                ui.pm.draw_pixmap(0, 0, t.as_ref(), &paint, Transform::from_row(k, 0.0, 0.0, k, x + 10.0 + (64.0 - tw) / 2.0, start + (h - th2) / 2.0), None);
            } else {
                ui.glyph("\u{f02e9}", 18.0, x + 14.0, start + h / 2.0, th.fg);
            }
            let ts = ui.txt(ui.size - 3.0, 600);
            ui.text("Image", &ts, x + 86.0, start + h / 2.0 - 8.0, th.fg);
            let ss = ui.txt(ui.size - 5.0, 400);
            ui.text(text, &ss, x + 86.0, start + h / 2.0 + 9.0, th.muted);
            ui.y = start + h + 2.0;
        } else {
            use crate::clip::Kind;
            let glyph = match kind {
                Kind::Link => "\u{f0339}",
                Kind::Path => "\u{f024b}",
                Kind::Code => "\u{f0169}",
                Kind::Colour(_) => "",
                _ => "\u{f0192}",
            };
            let row_y = ui.y;
            ui.row_pad(glyph, text, "", "", 96.0, false, Act::ClipCopy(id));
            if let Kind::Colour(c) = kind {
                // a swatch of the colour where the icon would be
                let rgb = crate::canvas::Rgba::new(((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0);
                let cy = row_y + (ui.y - row_y - 2.0) / 2.0;
                ui.rect(x + 12.0, cy - 8.0, 16.0, 16.0, 4.0, rgb);
                ui.stroke(x + 12.0, cy - 8.0, 16.0, 16.0, 4.0, th.line);
            }
        }
        let rh = ui.y - start - 2.0;
        if image.is_none() {
            ui.hit(IRect::new((x + w - 96.0) as i32, (start + rh / 2.0 - 14.0) as i32, 28, 28), Act::ClipPlumb(id));
            let c = ui.hv(th.on, th.muted.alpha(0.65));
            ui.glyph_center("\u{f0054}", 12.0, x + w - 82.0, start + rh / 2.0, c);
        }
        ui.hit(IRect::new((x + w - 66.0) as i32, (start + rh / 2.0 - 14.0) as i32, 28, 28), Act::ClipPin(id));
        let c = if pinned { th.on } else { ui.hv(th.fg, th.muted.alpha(0.6)) };
        ui.glyph_center(if pinned { "\u{f0403}" } else { "\u{f0931}" }, 12.0, x + w - 52.0, start + rh / 2.0, c);
        ui.hit(IRect::new((x + w - 36.0) as i32, (start + rh / 2.0 - 14.0) as i32, 28, 28), Act::ClipDelete(id));
        let c = ui.hv(th.crit, th.muted);
        ui.glyph_center("\u{f0156}", 12.0, x + w - 22.0, start + rh / 2.0, c);
    }
}

pub(super) fn wall_card(ui: &mut Ui, m: &Model) {
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let y = ui.y;
    let h = 76.0;
    let hot = ui.hit(IRect::new(x as i32, y as i32, w as i32, h as i32), Act::Cmd("worldwalls".into()));
    ui.card(x, y, w, h, false, hot);
    let (tx, ty, tw, tht) = (x + 10.0, y + 10.0, 112.0, 56.0);
    if let Some(t) = &m.wall_thumb {
        let k = tw / t.width() as f32;
        let paint = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..PixmapPaint::default() };
        let oy = ty + (tht - t.height() as f32 * k) / 2.0;
        ui.pm.draw_pixmap(0, 0, t.as_ref(), &paint, Transform::from_row(k, 0.0, 0.0, k, tx, oy), None);
    } else {
        ui.rect(tx, ty, tw, tht, 8.0, th.fg.alpha(0.08));
    }
    if hot {
        let c = th.fg.alpha(0.12 * ui.k);
        ui.rect(tx, ty, tw, tht, 8.0, c);
    }
    let world = { let mut c = m.world.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() };
    let ls = ui.txt(ui.size - 6.0, 700).tracking(0.8);
    ui.text(&world.to_uppercase(), &ls, x + 134.0, y + 22.0, th.muted);
    let ns = ui.txt(ui.size - 3.0, 700);
    ui.text_max(&m.wall_name, &ns, x + 134.0, y + 41.0, th.fg, w - 134.0 - 104.0);
    let ss = ui.txt(ui.size - 5.0, 400);
    let sub = if m.scene == "picture" { "Picture" } else if m.wall_video { "Video" } else { "Math art" };
    ui.text(sub, &ss, x + 134.0, y + 58.0, th.muted);
    let bw = 40.0;
    let bx = x + w - 2.0 * (bw + 8.0) - 2.0;
    let by = y + (h - bw) / 2.0;
    let paper = m.mood == "paper";
    let btns: [(&str, bool, Act); 2] = [
        (if paper { "\u{f00ba}" } else { "\u{f0594}" }, paper, Act::MoodToggle),
        ("\u{f02e9}", false, Act::Cmd("worldwalls".into())),
    ];
    for (i, (g, on, act)) in btns.into_iter().enumerate() {
        let cx = bx + i as f32 * (bw + 8.0);
        let hot = ui.hit(IRect::new(cx as i32, by as i32, bw as i32, bw as i32), act);
        let fill = if on { th.on } else if hot { ui.hv(th.hover, th.fg.alpha(0.07)) } else { th.fg.alpha(0.07) };
        ui.rect(cx, by, bw, bw, 12.0, fill);
        ui.glyph_center(g, 16.0, cx + bw / 2.0, by + bw / 2.0, if on { th.fg_on(th.on) } else { th.fg });
    }
    ui.y = y + h + 8.0;
}
