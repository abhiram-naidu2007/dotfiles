//! `hop daemon`: one small process for everything that has to listen all the time.
//!
//!   - trackpad gestures (XInput 2.4 swipe and pinch, read straight from the X server, no root)
//!   - hot corners (2 px input-only windows in each screen corner: no polling)
//!   - autotiling (i3 window events)
//!   - a thumbnail of each workspace for `hop spaces`, kept in $XDG_RUNTIME_DIR (RAM, gone at logout)
//!
//! Idle cost: blocked on two sockets. A thumbnail is taken at most every 1.5 s while windows change.

use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::xinput::{self, ConnectionExt as _, XIEventMask};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use crate::conf::Conf;
use crate::i3::{self, I3};
use crate::overlay::{GrabScratch, grab_screen_into};
use crate::tile;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn fixed(v: i32) -> f32 {
    v as f32 / 65536.0
}

/// Where the workspace pictures live: the runtime dir (memory only, private to the user).
/// Without one, a private folder in ~/.cache, never /tmp: the pictures show what is on screen.
pub fn spaces_dir() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
        Some(run) => PathBuf::from(run).join("hop/spaces"),
        None => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache/hop/spaces"),
    }
}

/// Save a thumbnail of every workspace on screen now, reusing `scratch` and `ws_buf`.
pub fn capture_into(conn: &RustConnection, root: Window, w: u16, h: u16, i3: &mut I3, scratch: &mut GrabScratch, ws_buf: &mut Vec<u8>) -> Res<()> {
    const SCALE: usize = 4;
    let wss = i3.ask(i3::GET_WORKSPACES, "")?;
    let Some((tw, th)) = grab_screen_into(conn, root, w, h, SCALE, scratch) else { return Ok(()) };
    let rgba = &scratch.rgba;
    let dir = spaces_dir();
    std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700).create(&dir)?;
    for ws in wss.as_array().into_iter().flatten().filter(|w| w["visible"].as_bool() == Some(true)) {
        let r = i3::rect(&ws["rect"]);
        let (x0, y0) = (r.x.max(0) as usize / SCALE, r.y.max(0) as usize / SCALE);
        if x0 >= tw || y0 >= th {
            continue;
        }
        let (cw, ch) = ((r.w.max(0) as usize / SCALE).min(tw - x0), (r.h.max(0) as usize / SCALE).min(th - y0));
        ws_buf.clear();
        use std::io::Write;
        let _ = writeln!(ws_buf, "{cw} {ch}");
        for y in y0..y0 + ch {
            ws_buf.extend_from_slice(&rgba[(y * tw + x0) * 4..(y * tw + x0 + cw) * 4]);
        }
        let name = ws["name"].as_str().unwrap_or("?").replace('/', "_");
        let tmp = dir.join(format!(".{name}.tmp"));
        std::fs::write(&tmp, &*ws_buf)?;
        std::fs::rename(&tmp, dir.join(format!("{name}.thumb")))?;
    }
    Ok(())
}

/// Save a thumbnail of every workspace on screen now.
pub fn capture(conn: &RustConnection, root: Window, w: u16, h: u16, i3: &mut I3) -> Res<()> {
    let mut scratch = GrabScratch::default();
    let mut ws_buf = Vec::new();
    capture_into(conn, root, w, h, i3, &mut scratch, &mut ws_buf)
}

pub fn load_thumb(name: &str) -> Option<(u32, u32, Vec<u8>)> {
    let mut b = std::fs::read(spaces_dir().join(format!("{}.thumb", name.replace('/', "_")))).ok()?;
    let nl = b.iter().position(|&c| c == b'\n')?;
    let head = std::str::from_utf8(&b[..nl]).ok()?;
    let (w, h) = head.split_once(' ')?;
    let (w, h): (u32, u32) = (w.parse().ok()?, h.parse().ok()?);
    b.drain(..=nl);
    (b.len() == (w * h * 4) as usize).then_some((w, h, b))
}

struct Corner {
    win: Window,
    name: &'static str,
    x: i16,
    y: i16,
    armed: Arc<AtomicBool>,
}

pub fn run() -> Res<()> {
    // one copy per display: the abstract socket name is taken while a daemon lives
    let display = std::env::var("DISPLAY").unwrap_or_default();
    let addr = SocketAddr::from_abstract_name(format!("hop-daemon{display}").as_bytes())?;
    let Ok(_lock) = UnixListener::bind_addr(&addr) else { return Ok(()) };

    let conf = Arc::new(Conf::load());
    let (conn, screen) = x11rb::connect(None)?;
    let conn = Arc::new(conn);
    let s = conn.setup().roots[screen].clone();
    let (root, sw, sh) = (s.root, s.width_in_pixels, s.height_in_pixels);

    // gestures need XInput 2.4 (Xorg 21.1 and xf86-input-libinput 1.2)
    let xi = conn.xinput_xi_query_version(2, 4)?.reply()?;
    let gestures = (xi.major_version, xi.minor_version) >= (2, 4);
    if gestures {
        let lo = (1u32 << 27) | (1 << 28) | (1 << 29) | (1 << 30) | (1 << 31);
        let mask = xinput::EventMask { deviceid: 1, mask: vec![XIEventMask::from(lo), XIEventMask::from(1u32)] };
        conn.xinput_xi_select_events(root, &[mask])?;
    } else {
        eprintln!("hop: XInput {}.{} has no gestures", xi.major_version, xi.minor_version);
    }

    // hot corners
    let mons = {
        let mut ov_mons = Vec::new();
        if let Ok(r) = x11rb::protocol::randr::ConnectionExt::randr_get_monitors(&*conn, root, true).map(|c| c.reply())
            && let Ok(r) = r {
                ov_mons = r.monitors.iter().map(|m| (m.x as i32, m.y as i32, m.width as i32, m.height as i32)).collect();
            }
        if ov_mons.is_empty() { vec![(0, 0, sw as i32, sh as i32)] } else { ov_mons }
    };
    let mut corners = Vec::new();
    for &(mx, my, mw, mh) in &mons {
        for (name, cx, cy) in [("corner-tl", mx, my), ("corner-tr", mx + mw - 2, my), ("corner-bl", mx, my + mh - 2), ("corner-br", mx + mw - 2, my + mh - 2)] {
            if !conf.has(name) {
                continue;
            }
            let win = conn.generate_id()?;
            let aux = CreateWindowAux::new().override_redirect(1).event_mask(EventMask::ENTER_WINDOW | EventMask::LEAVE_WINDOW);
            conn.create_window(0, win, root, cx as i16, cy as i16, 2, 2, 0, WindowClass::INPUT_ONLY, 0, &aux)?;
            conn.map_window(win)?;
            corners.push(Corner { win, name, x: cx as i16, y: cy as i16, armed: Arc::new(AtomicBool::new(true)) });
        }
    }
    let corner_wins: Vec<Window> = corners.iter().map(|c| c.win).collect();
    conn.flush()?;

    // i3 side: autotiling, keeping the corners on top, asking for thumbnails
    let (tx, rx) = mpsc::channel::<()>();
    {
        let conn = conn.clone();
        let wins = corner_wins.clone();
        std::thread::spawn(move || loop {
            if let Err(e) = watch_i3(&conn, &wins, &tx) {
                eprintln!("hop: i3: {e}; reconnecting");
            }
            std::thread::sleep(Duration::from_millis(500));
        });
    }
    // thumbnails: coalesce bursts, at most one every 1.5 s
    {
        let conn = conn.clone();
        std::thread::spawn(move || {
            let mut i3 = None;
            let mut last = Instant::now() - Duration::from_secs(10);
            let mut scratch = GrabScratch::default();
            let mut ws_buf = Vec::new();
            while rx.recv().is_ok() {
                while rx.recv_timeout(Duration::from_millis(400)).is_ok() {}
                let wait = Duration::from_millis(1500).saturating_sub(last.elapsed());
                std::thread::sleep(wait);
                while rx.try_recv().is_ok() {}
                if i3.is_none() {
                    i3 = I3::connect().ok();
                }
                if let Some(c) = i3.as_mut()
                    && capture_into(&conn, root, sw, sh, c, &mut scratch, &mut ws_buf).is_err() {
                        i3 = None;
                    }
                last = Instant::now();
            }
        });
    }

    // X side: gestures and corners
    let debug = std::env::var_os("HOP_DEBUG").is_some();
    let swipe = Mutex::new((0u32, 0f32, 0f32));
    let mut pinch = (0u32, 1f32);
    loop {
        match conn.wait_for_event()? {
            Event::XinputGestureSwipeBegin(e) => *swipe.lock().unwrap() = (e.detail, 0.0, 0.0),
            Event::XinputGestureSwipeUpdate(e) => {
                let mut s = swipe.lock().unwrap();
                s.1 += fixed(e.delta_unaccel_x);
                s.2 += fixed(e.delta_unaccel_y);
            }
            Event::XinputGestureSwipeEnd(e) => {
                let (fingers, dx, dy) = *swipe.lock().unwrap();
                let cancelled = u32::from(e.flags) & 1 != 0;
                if debug {
                    eprintln!("hop: swipe {fingers} fingers dx {dx:.0} dy {dy:.0}{}", if cancelled { " (cancelled)" } else { "" });
                }
                if let Some(dir) = direction(dx, dy).filter(|_| !cancelled && fingers >= 3) {
                    conf.fire(&format!("swipe{}-{dir}", fingers.min(4)));
                }
            }
            Event::XinputGesturePinchBegin(e) => pinch = (e.detail, 1.0),
            Event::XinputGesturePinchUpdate(e) => pinch.1 = fixed(e.scale),
            Event::XinputGesturePinchEnd(e) => {
                let cancelled = u32::from(e.flags) & 1 != 0;
                if debug {
                    eprintln!("hop: pinch {} fingers scale {:.2}", pinch.0, pinch.1);
                }
                if !cancelled && pinch.0 >= 3 {
                    if pinch.1 < 0.75 {
                        conf.fire("pinch-in");
                    } else if pinch.1 > 1.3 {
                        conf.fire("pinch-out");
                    }
                }
            }
            Event::EnterNotify(e) => {
                if let Some(c) = corners.iter().find(|c| c.win == e.event)
                    && c.armed.swap(false, Ordering::SeqCst) {
                        let (conn, conf, name, x, y, armed) = (conn.clone(), conf.clone(), c.name, c.x, c.y, c.armed.clone());
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_millis(110));
                            let still = conn.query_pointer(root).ok().and_then(|c| c.reply().ok()).is_some_and(|p| (p.root_x - x).abs() <= 3 && (p.root_y - y).abs() <= 3);
                            if still && !fullscreen() {
                                conf.fire(name);
                            } else {
                                armed.store(true, Ordering::SeqCst);
                            }
                        });
                    }
            }
            Event::LeaveNotify(e) => {
                if let Some(c) = corners.iter().find(|c| c.win == e.event) {
                    c.armed.store(true, Ordering::SeqCst);
                }
            }
            _ => {}
        }
    }
}

/// Which way a swipe went, or None when it was too short to mean anything.
pub fn direction(dx: f32, dy: f32) -> Option<&'static str> {
    const MIN: f32 = 90.0;
    if dx.abs().max(dy.abs()) < MIN {
        return None;
    }
    Some(if dx.abs() > dy.abs() * 1.2 {
        if dx < 0.0 { "left" } else { "right" }
    } else if dy.abs() > dx.abs() * 1.2 {
        if dy < 0.0 { "up" } else { "down" }
    } else {
        return None;
    })
}

fn fullscreen() -> bool {
    let Ok(mut i3) = I3::connect() else { return false };
    let Ok(tree) = i3.ask(i3::GET_TREE, "") else { return false };
    let mut full = false;
    i3::walk(&tree, None, &mut |n, _| {
        if n["focused"].as_bool() == Some(true) && n["fullscreen_mode"].as_i64().unwrap_or(0) != 0 {
            full = true;
        }
    });
    full
}

fn watch_i3(conn: &RustConnection, corners: &[Window], thumbs: &mpsc::Sender<()>) -> Res<()> {
    let mut events = I3::connect()?;
    events.subscribe(r#"["window", "workspace"]"#)?;
    let mut cmd = I3::connect()?;
    if !crate::conf::dry() {
        let _ = thumbs.send(());
    }
    loop {
        let (kind, ev) = events.read()?;
        if kind & 0x8000_0000 == 0 {
            continue;
        }
        let change = ev["change"].as_str().unwrap_or("");
        if change == "title" || change == "mark" || change == "urgent" {
            continue;
        }
        for &w in corners {
            let _ = conn.configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
        }
        let _ = conn.flush();
        if crate::conf::dry() {
            continue;
        }
        let _ = thumbs.send(());
        // window events only (workspace events carry "current", not "container")
        if ev.get("container").is_some() && tile::enabled() && matches!(change, "focus" | "new" | "move" | "floating" | "fullscreen_mode" | "close") {
            let tree = cmd.ask(i3::GET_TREE, "")?;
            if let Some((_, c)) = tile::wanted(&tree) {
                cmd.run(c)?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::direction;

    #[test]
    fn swipes() {
        assert_eq!(direction(-300.0, 20.0), Some("left"));
        assert_eq!(direction(250.0, -40.0), Some("right"));
        assert_eq!(direction(10.0, -200.0), Some("up"));
        assert_eq!(direction(-5.0, 180.0), Some("down"));
        assert_eq!(direction(40.0, 30.0), None);
        assert_eq!(direction(200.0, 190.0), None);
    }
}
