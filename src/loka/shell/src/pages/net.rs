//! Wi-Fi, the cable, the hotspot and Bluetooth.
use super::*;

/// What a Mac's network menu says about the connection: where the internet comes from.
pub(super) fn internet_note(wf: &crate::services::Wifi) -> Option<&'static str> {
    match wf.internet {
        2 => Some("Sign-in page: open a browser to log in to this network"),
        3 | 1 if !wf.ssid.is_empty() || wf.wired => Some("Connected, but no internet"),
        _ => None,
    }
}

/// Ethernet as one line: where the internet comes from, or why it does not.
pub(super) fn eth_line(e: &crate::services::Eth, probe: &Option<(bool, String)>) -> (String, bool) {
    if !e.carrier {
        return ("No cable".into(), false);
    }
    if e.sharing {
        return (format!("Sharing out ({}) · no internet from the cable", e.conn), false);
    }
    match probe {
        Some((false, url)) if e.active && !url.is_empty() => return ("Sign-in needed · click to open the login page".into(), false),
        Some((false, _)) if e.active => return (format!("No internet through the cable · {}", e.ip), false),
        Some((true, _)) if e.active && !e.default => return (format!("Connected · {} · Wi-Fi is used first", e.ip), true),
        _ => {}
    }
    if e.default {
        return (format!("Connected · {}", e.ip), true);
    }
    if e.active {
        return (format!("Cable in, no internet · {}", if e.ip.is_empty() { "no address".into() } else { e.ip.clone() }), false);
    }
    ("Cable in, setting up…".into(), false)
}

pub(super) fn hotspot_line(x: &crate::model::NetExtra) -> (String, bool) {
    let s = x.hotspot.as_str();
    if let Some(rest) = s.strip_prefix("on ") {
        // "on SSID CLIENTS IFACE": the name may hold spaces, the last two words do not
        let mut parts: Vec<&str> = rest.rsplitn(3, ' ').collect();
        parts.reverse();
        let n: i32 = parts.get(1).and_then(|c| c.parse().ok()).unwrap_or(0);
        let who = match n { 0 => "no one joined yet".to_owned(), 1 => "1 device".to_owned(), n => format!("{n} devices") };
        return (format!("On · {} · {who}", parts.first().copied().unwrap_or("")), true);
    }
    if let Some(why) = s.strip_prefix("unavailable ") {
        return (why.to_owned(), false);
    }
    (if x.busy { "Working…".into() } else { "Off · share this laptop's internet over Wi-Fi".into() }, false)
}

pub(super) fn wifi(ui: &mut Ui, m: &Model) {
    ui.header("Network", Some(("\u{f0450}", Act::WifiScan)));
    let th = ui.th;
    let (x, w) = (ui.x, ui.w);
    let enabled = m.wifi.as_ref().map(|w| w.enabled).unwrap_or(false);
    let wsub = match &m.wifi {
        Some(wf) if !wf.ssid.is_empty() => {
            let mut s = format!("{} · {}", wf.ssid, if wf.ip.is_empty() { "getting an address…".into() } else { format!("{} · router {}", wf.ip, wf.router) });
            if let Some(n) = internet_note(wf) { s = format!("{} · {n}", wf.ssid); }
            s
        }
        Some(wf) if wf.enabled => "Not connected".into(),
        _ => String::new(),
    };
    ui.toggle_sub("Wi-Fi", &wsub, "\u{f05a9}", enabled, Act::WifiToggle);
    let hs = hotspot_line(&m.net_x);
    ui.toggle_sub("Personal Hotspot", &hs.0, "\u{f0003}", hs.1, Act::Hotspot);
    if hs.1 && !m.net_x.hs_qr.is_empty() {
        // the join code: a phone's camera reads it and joins without typing
        let q = &m.net_x.hs_qr;
        let cell = (132.0 / q.len() as f32).floor().max(2.0);
        let side = cell * q.len() as f32;
        let (cy, ch) = (ui.y, side + 24.0);
        ui.card(x, cy, w, ch, false, false);
        let (qx, qy) = (x + 12.0, cy + 12.0);
        ui.rect(qx - 6.0, qy - 6.0, side + 12.0, side + 12.0, 6.0, crate::canvas::Rgba::new(1.0, 1.0, 1.0, 1.0));
        for (r, row) in q.iter().enumerate() {
            for (c, dark) in row.iter().enumerate() {
                if *dark {
                    ui.rect(qx + c as f32 * cell, qy + r as f32 * cell, cell, cell, 0.0, crate::canvas::Rgba::new(0.0, 0.0, 0.0, 1.0));
                }
            }
        }
        let tx = qx + side + 22.0;
        let ts = ui.txt(ui.size - 3.0, 700);
        let ss = ui.txt(ui.size - 5.0, 400);
        let tw = x + w - tx - 12.0;
        ui.text_max("Scan to join", &ts, tx, cy + 26.0, th.fg, tw);
        ui.text_max("Point a phone's camera at the code.", &ss, tx, cy + 48.0, th.muted, tw);
        ui.text_max(&m.net_x.hs_name, &ts, tx, cy + 80.0, th.fg, tw);
        ui.text_max(&format!("Password  {}", m.net_x.hs_pass), &ss, tx, cy + 102.0, th.muted, tw);
        ui.y = cy + ch + 8.0;
    }
    if let Some(e) = m.wifi.as_ref().and_then(|wf| wf.eth.as_ref()) {
        let (sub, on) = eth_line(e, &m.net_x.eth_probe);
        let act = match &m.net_x.eth_probe {
            Some((false, url)) if !url.is_empty() => Act::Exec(vec!["xdg-open".into(), url.clone()]),
            _ => settings_app("network"),
        };
        ui.row("\u{f0200}", "Ethernet", &sub, if on { "\u{f012c}" } else { "" }, on, act);
    }
    if let Some((on, ip)) = &m.net_x.vpn {
        let sub = if *on { format!("Connected · {ip}") } else { "Off".into() };
        ui.toggle_sub("Tailscale VPN", &sub, "\u{f0582}", *on, Act::Vpn);
    }
    ui.space(2.0);
    let y = ui.y;
    let bw = (w - 20.0) / 3.0;
    ui.button(x, y, bw, 34.0, "\u{f001d}", "Airplane", !enabled && m.bt.as_ref().map(|b| !b.powered).unwrap_or(true), Act::Cmd("airplane".into()));
    ui.button(x + bw + 10.0, y, bw, 34.0, "\u{f0415}", "Hidden…", false, Act::Exec(vec!["nm-connection-editor".into(), "--create".into(), "--type=802-11-wireless".into()]));
    ui.button(x + 2.0 * (bw + 10.0), y, bw, 34.0, "\u{f0493}", "Settings…", false, settings_app("wifi"));
    ui.y = y + 44.0;
    if let Some(ssid) = &m.pw_for {
        let y = ui.y;
        let h = 44.0;
        ui.card(x, y, w, h, true, false);
        ui.glyph("\u{f033e}", 14.0, x + 12.0, y + h / 2.0, th.muted);
        let st = ui.txt(ui.size - 3.0, 500);
        if m.pw_text.is_empty() {
            ui.text_max(&format!("Password for {ssid}"), &st, x + 36.0, y + h / 2.0, th.muted, w - 90.0);
        } else {
            let dots: String = "•".repeat(m.pw_text.chars().count());
            ui.text_max(&dots, &st, x + 36.0, y + h / 2.0, th.fg, w - 90.0);
        }
        ui.hit(IRect::new((x + w - 44.0) as i32, (y + 6.0) as i32, 36, 32), Act::WifiConnectTyped);
        let c = if m.pw_text.is_empty() { th.fg.alpha(0.1) } else { ui.hv(th.fg, th.on) };
        ui.rect(x + w - 44.0, y + 6.0, 36.0, 32.0, 10.0, c);
        ui.glyph_center("\u{f0054}", 13.0, x + w - 26.0, y + 22.0, if m.pw_text.is_empty() { th.muted } else { th.fg_on(th.on) });
        ui.y = y + h + 8.0;
    }
    if m.wifi_busy && m.nets.is_empty() {
        ui.note("Scanning…");
    }
    for n in m.nets.iter().take(30) {
        let sec = match n.security {
            "open" => "Open",
            "eap" => "Enterprise",
            _ => "Secured",
        };
        let sub = format!("{sec} · {}%{}", n.strength, if n.known { " · saved" } else { "" });
        let start_y = ui.y;
        let right = if n.connected { "\u{f012c}" } else { "" };
        let rpad = if n.known && !n.connected { 36.0 } else { 0.0 };
        ui.row_pad(wifi_glyph(true, "x", n.strength), &n.ssid, &sub, right, rpad, n.connected, Act::WifiPick(n.ssid.clone()));
        if n.known && !n.connected {
            let rh = ui.y - start_y - 2.0;
            let fx = x + w - 36.0;
            ui.hit(IRect::new(fx as i32, (start_y + rh / 2.0 - 14.0) as i32, 28, 28), Act::WifiForget(n.ssid.clone()));
            let c = ui.hv(th.crit, th.muted);
            ui.glyph_center("\u{f0156}", 13.0, fx + 14.0, start_y + rh / 2.0, c);
        }
    }
}

pub(super) fn bt(ui: &mut Ui, m: &Model) {
    ui.header("Bluetooth", Some(("\u{f0450}", Act::BtScan)));
    let (x, w) = (ui.x, ui.w);
    let on = m.bt.as_ref().map(|b| b.powered).unwrap_or(false);
    ui.toggle("Bluetooth", "\u{f00af}", on, Act::BtToggle);
    if on {
        let devs = &m.bt_devs;
        if devs.is_empty() {
            if m.bt_scanning {
                ui.empty("\u{f00af}", "Scanning…", "Nearby devices show here.");
            } else {
                ui.empty("\u{f00b2}", "No devices", "Press refresh to scan.");
            }
        }
        for d in devs.iter().take(12) {
            let g = match d.icon.as_str() {
                "audio-headset" | "audio-headphones" => "\u{f186f}",
                "input-mouse" => "\u{f037d}",
                "input-keyboard" => "\u{f030c}",
                "audio-speakers" | "audio-speaker" => "\u{f04c3}",
                "phone" => "\u{f011c}",
                "watch" => "\u{f0596}",
                _ => "\u{f00af}",
            };
            let sub = if d.connected { "Connected".to_owned() } else if d.paired { "Paired".to_owned() } else { "Available".to_owned() }
                + &if d.battery >= 0 { format!(" · {}%", d.battery) } else { String::new() };
            ui.row(g, &d.name, &sub, if d.connected { "\u{f012c}" } else { "" }, d.connected, Act::BtDevice(d.path.clone()));
        }
    }
    let y = ui.y + 4.0;
    let bw = (w - 20.0) / 3.0;
    ui.button(x, y, bw, 34.0, "\u{f0552}", "Send files…", false, Act::Exec(vec!["blueman-sendto".into()]));
    ui.button(x + bw + 10.0, y, bw, 34.0, "\u{f00af}", "Adapter…", false, Act::Exec(vec!["blueman-adapters".into()]));
    ui.button(x + 2.0 * (bw + 10.0), y, bw, 34.0, "\u{f0493}", "Settings…", false, settings_app("bluetooth"));
    ui.y = y + 44.0;
}
