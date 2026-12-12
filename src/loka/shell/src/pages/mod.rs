use std::time::Instant;

use chrono::{Datelike, Local, NaiveDate};
use tiny_skia::{PixmapPaint, Transform};

use crate::canvas::IRect;
use crate::dot;
use crate::model::Model;
use crate::ui::{Act, Slider, Ui};

mod home;
mod net;
mod system;
mod lists;
use home::*;
use net::*;
use system::*;
use lists::*;

pub fn draw(page: &str, ui: &mut Ui, m: &Model, now: Instant) {
    match page {
        "wifi" => wifi(ui, m),
        "bt" => bt(ui, m),
        "audio" => audio(ui, m),
        "power" => power(ui, m),
        "cal" => calendar(ui, m),
        "notif" => notifications(ui, m),
        "clip" => clipboard(ui, m),
        "settings" => settings(ui, m),
        "battery" => battery(ui, m),
        "record" => record(ui, m),
        "window" => window(ui, m),
        _ => main(ui, m, now),
    }
}

/// Open the Settings window on a pane (loka/bin/loka-settings).
fn settings_app(pane: &str) -> Act {
    let home = std::env::var("HOME").unwrap_or_default();
    Act::Exec(vec![format!("{home}/.local/bin/loka-settings"), pane.to_owned()])
}

fn wifi_glyph(enabled: bool, ssid: &str, strength: i32) -> &'static str {
    if !enabled {
        "\u{f092e}"
    } else if ssid.is_empty() {
        "\u{f092b}"
    } else if strength > 66 {
        "\u{f0928}"
    } else if strength > 33 {
        "\u{f0925}"
    } else {
        "\u{f091f}"
    }
}

fn vol_glyph(level: f32, muted: bool) -> &'static str {
    if muted {
        "\u{f075f}"
    } else if level > 0.66 {
        "\u{f057e}"
    } else if level > 0.33 {
        "\u{f0580}"
    } else {
        "\u{f057f}"
    }
}

/// Time since a notification arrived: "now", "5m", "2h", then the clock time.
fn age(n: &crate::model::Notif, now: i64) -> String {
    match now - n.stamp {
        s if s < 60 => "now".into(),
        s if s < 3600 => format!("{}m", s / 60),
        s if s < 6 * 3600 => format!("{}h", s / 3600),
        _ => n.time.clone(),
    }
}

#[allow(clippy::too_many_arguments)]
fn tile(ui: &mut Ui, x: f32, y: f32, w: f32, glyph: &str, title: &str, sub: &str, on: bool, act: Act, toggle: Act) {
    let h = 60.0;
    let hot = ui.hit(IRect::new((x + 52.0) as i32, y as i32, (w - 52.0) as i32, h as i32), act);
    ui.card(x, y, w, h, false, hot);
    let th = ui.th;
    let thot = ui.hit(IRect::new((x + 8.0) as i32, (y + 10.0) as i32, 40, 40), toggle);
    let circ = if on { th.on } else if thot { ui.hv(th.fg.alpha(0.2), th.fg.alpha(0.12)) } else { th.fg.alpha(0.12) };
    ui.rect(x + 10.0, y + 12.0, 36.0, 36.0, 18.0, circ);
    ui.glyph_center(glyph, 16.0, x + 28.0, y + 30.0, if on { th.fg_on(th.on) } else { th.fg });
    let ts = ui.txt(ui.size - 3.0, 700);
    ui.text_max(title, &ts, x + 56.0, y + 22.0, th.fg, w - 64.0);
    let ss = ui.txt(ui.size - 5.0, 400);
    ui.text_max(sub, &ss, x + 56.0, y + 40.0, th.muted, w - 64.0);
}
