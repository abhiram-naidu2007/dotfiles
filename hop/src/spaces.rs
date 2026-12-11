//! `hop spaces`: Mission Control. Every workspace as a picture over the blurred desktop.
//! Click one or press its number; arrows or h j k l choose, Enter goes, Shift+number sends the
//! focused window there, n opens a fresh space, Esc closes.
//! `hop desktop`: show the desktop (a free workspace); again goes back.

use serde_json::Value;
use tiny_skia::{FillRule, FilterQuality, IntSize, Mask, Pixmap, PixmapPaint, Transform};

use crate::daemon::{capture, load_thumb};
use crate::i3::{self, I3};
use crate::look::{self, Rgba};
use crate::overlay::{Input, Overlay, grab_screen, sym};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

struct Space {
    name: String,
    num: i64,
    focused: bool,
    apps: Vec<String>,
    thumb: Option<Pixmap>,
}

fn apps_by_workspace(tree: &Value) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    i3::walk(tree, None, &mut |n, _| {
        if n["type"].as_str() == Some("workspace") {
            let mut apps: Vec<String> = Vec::new();
            i3::walk(n, None, &mut |m, _| {
                if !m["window"].is_null() {
                    let c = m["window_properties"]["class"].as_str().unwrap_or("?").to_lowercase();
                    if !apps.contains(&c) {
                        apps.push(c);
                    }
                }
            });
            out.push((n["name"].as_str().unwrap_or("").to_owned(), apps));
        }
    });
    out
}

fn free_number(wss: &Value) -> i64 {
    let used: Vec<i64> = wss.as_array().into_iter().flatten().filter_map(|w| w["num"].as_i64()).collect();
    (1..).find(|n| !used.contains(n)).unwrap_or(1)
}

pub fn desktop() -> Res<()> {
    let mut i3 = I3::connect()?;
    let tree = i3.ask(i3::GET_TREE, "")?;
    let wss = i3.ask(i3::GET_WORKSPACES, "")?;
    let cur = wss.as_array().into_iter().flatten().find(|w| w["focused"].as_bool() == Some(true)).and_then(|w| w["name"].as_str()).unwrap_or("").to_owned();
    let empty = apps_by_workspace(&tree).into_iter().find(|(n, _)| *n == cur).is_none_or(|(_, a)| a.is_empty());
    if empty {
        i3.run("workspace back_and_forth")?;
    } else {
        i3.run(&format!("workspace number {}", free_number(&wss)))?;
    }
    Ok(())
}

/// The workspace one step along on this output (`by` -1 or +1), as a swipe moves on a Mac:
/// no wrapping round at the ends. Past the last one there is a new empty workspace, as in
/// niri, unless this one is already empty. `take` brings the focused window along.
pub fn step(by: i32, take: bool) -> Res<()> {
    let mut i3 = I3::connect()?;
    let wss = i3.ask(i3::GET_WORKSPACES, "")?;
    let all: Vec<&Value> = wss.as_array().into_iter().flatten().collect();
    let Some(cur) = all.iter().find(|w| w["focused"].as_bool() == Some(true)) else { return Ok(()) };
    let output = cur["output"].as_str().unwrap_or("");
    let mut here: Vec<&&Value> = all.iter().filter(|w| w["output"].as_str() == Some(output)).collect();
    // i3's own order: numbered ones by number, then named ones by name
    here.sort_by_key(|w| (w["num"].as_i64().filter(|n| *n >= 0).unwrap_or(i64::MAX), w["name"].as_str().unwrap_or("").to_owned()));
    let i = here.iter().position(|w| w["focused"].as_bool() == Some(true)).unwrap_or(0) as i32 + by;
    let target = if (0..here.len() as i32).contains(&i) {
        let name = here[i as usize]["name"].as_str().unwrap_or("").replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{name}\"")
    } else if by > 0 {
        let tree = i3.ask(i3::GET_TREE, "")?;
        let cur_name = cur["name"].as_str().unwrap_or("");
        let empty = apps_by_workspace(&tree).into_iter().find(|(n, _)| n == cur_name).is_none_or(|(_, a)| a.is_empty());
        if empty {
            return Ok(());
        }
        let num = cur["num"].as_i64().unwrap_or(0).max(0);
        let used: Vec<i64> = all.iter().filter_map(|w| w["num"].as_i64()).collect();
        let n = (num + 1..).find(|n| !used.contains(n)).unwrap_or(num + 1);
        format!("number {n}")
    } else {
        return Ok(());
    };
    if take {
        i3.run(&format!("move container to workspace {target}, workspace {target}"))?;
    } else {
        i3.run(&format!("workspace {target}"))?;
    }
    Ok(())
}

fn pixmap(w: u32, h: u32, rgba: Vec<u8>) -> Option<Pixmap> {
    Pixmap::from_vec(rgba, IntSize::from_wh(w, h)?)
}

pub fn run() -> Res<()> {
    let mut i3 = I3::connect()?;
    let mut ov = Overlay::new()?;
    // a fresh picture of what is on screen now, before the overlay covers it
    let _ = capture(&ov.conn, ov.root, ov.width, ov.height, &mut i3);
    let bg = grab_screen(&ov.conn, ov.root, ov.width, ov.height, 8).and_then(|(w, h, d)| pixmap(w as u32, h as u32, d));
    let wss = i3.ask(i3::GET_WORKSPACES, "")?;
    let tree = i3.ask(i3::GET_TREE, "")?;
    let apps = apps_by_workspace(&tree);
    let mut spaces: Vec<Space> = wss
        .as_array()
        .into_iter()
        .flatten()
        .map(|w| {
            let name = w["name"].as_str().unwrap_or("").to_owned();
            Space {
                num: w["num"].as_i64().unwrap_or(-1),
                focused: w["focused"].as_bool() == Some(true),
                apps: apps.iter().find(|(n, _)| *n == name).map(|(_, a)| a.clone()).unwrap_or_default(),
                thumb: load_thumb(&name).and_then(|(w, h, d)| pixmap(w, h, d)),
                name,
            }
        })
        .collect();
    spaces.sort_by_key(|s| (s.num < 0, s.num));
    let new_num = free_number(&wss);
    let mons = ov.monitors();
    let (px, py) = ov.pointer();
    let mon = *mons.iter().find(|m| px >= m.x && px < m.x + m.w && py >= m.y && py < m.y + m.h).unwrap_or(&mons[0]);

    let n = spaces.len() + 1;
    let cols = if n <= 3 { n } else if n <= 8 { n.div_ceil(2) } else { 4.max((n as f32).sqrt().ceil() as usize) };
    let rows = n.div_ceil(cols);
    let (gap, margin, cap) = (36.0f32, 80.0f32, 46.0f32);
    let aspect = mon.h as f32 / mon.w as f32;
    let mut tw = (mon.w as f32 - 2.0 * margin - (cols - 1) as f32 * gap) / cols as f32;
    let max_h = mon.h as f32 - 2.0 * margin - 40.0;
    while rows as f32 * (tw * aspect + cap) + (rows - 1) as f32 * gap > max_h {
        tw -= 8.0;
    }
    let th = (tw * aspect).round();
    let tw = tw.round();
    let total_w = cols as f32 * tw + (cols - 1) as f32 * gap;
    let total_h = rows as f32 * (th + cap) + (rows - 1) as f32 * gap;
    let ox = mon.x as f32 + (mon.w as f32 - total_w) / 2.0;
    let oy = mon.y as f32 + (mon.h as f32 - total_h) / 2.0 - 10.0;
    let at = |i: usize| (ox + (i % cols) as f32 * (tw + gap), oy + (i / cols) as f32 * (th + cap + gap));

    let mut sel = spaces.iter().position(|s| s.focused).unwrap_or(0);
    ov.grab()?;
    let look = &ov.look;
    let radius = if look.radius == 0.0 { 0.0 } else { 10.0 };
    // the selection ring must read on the darkened desktop: ink worlds use their paper colour
    let luma = |c: Rgba| 0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2;
    let ring = if luma(look.edge) < 0.35 { look.bg } else { look.edge };
    loop {
        let l = &ov.look;
        let mut pm = Pixmap::new(ov.width as u32, ov.height as u32).ok_or("hop: no memory")?;
        if let Some(b) = &bg {
            let t = Transform::from_scale(ov.width as f32 / b.width() as f32, ov.height as f32 / b.height() as f32);
            pm.draw_pixmap(0, 0, b.as_ref(), &PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() }, t, None);
        }
        look::fill(&mut pm, 0.0, 0.0, ov.width as f32, ov.height as f32, 0.0, Rgba(0.0, 0.0, 0.0, 0.55));
        for i in 0..n {
            let (x, y) = at(i);
            let chosen = i == sel;
            let mut tile = Pixmap::new(tw as u32, th as u32).ok_or("hop: no memory")?;
            match spaces.get(i).and_then(|s| s.thumb.as_ref()) {
                Some(t) => {
                    let tr = Transform::from_scale(tw / t.width() as f32, th / t.height() as f32);
                    tile.draw_pixmap(0, 0, t.as_ref(), &PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() }, tr, None);
                }
                None => look::fill(&mut tile, 0.0, 0.0, tw, th, 0.0, Rgba(1.0, 1.0, 1.0, 0.10)),
            }
            if spaces.get(i).is_none() || spaces[i].thumb.is_none() {
                let big = if i < spaces.len() { spaces[i].name.clone() } else { "+".into() };
                let s = th * 0.32;
                let w = l.text_w(&big, s, false);
                look::text(&mut tile, l, &big, (tw - w) / 2.0, th / 2.0 + s * 0.36, s, Rgba(1.0, 1.0, 1.0, 0.55), false);
            }
            if let Some(path) = look::rounded(0.0, 0.0, tw, th, radius) {
                let mut mask = Mask::new(tw as u32, th as u32).ok_or("hop: no memory")?;
                mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
                tile.apply_mask(&mask);
            }
            pm.draw_pixmap(x as i32, y as i32, tile.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            if chosen {
                look::stroke(&mut pm, x - 5.0, y - 5.0, tw + 10.0, th + 10.0, radius + 4.0, 3.0, ring);
            } else {
                look::stroke(&mut pm, x, y, tw, th, radius, 1.0, Rgba(1.0, 1.0, 1.0, 0.18));
            }
            // caption: number, then the apps on it
            let (title, sub) = match spaces.get(i) {
                Some(s) => (s.name.clone(), if s.apps.is_empty() { "empty".to_owned() } else { s.apps.join(" · ") }),
                None => (format!("{new_num}"), "new space (n)".to_owned()),
            };
            let tsize = 19.0;
            let base = y + th + 28.0;
            let wnum = look::text(&mut pm, l, &title, x + 2.0, base, tsize, Rgba(1.0, 1.0, 1.0, 1.0), false);
            let sub: String = sub.chars().take(((tw - wnum - 20.0) / 7.5).max(4.0) as usize).collect();
            look::text(&mut pm, l, &sub, x + wnum + 12.0, base - 1.0, 14.0, Rgba(1.0, 1.0, 1.0, 0.72), true);
            if spaces.get(i).is_some_and(|s| s.focused) {
                look::fill(&mut pm, x + tw - 14.0, base - 11.0, 8.0, 8.0, 4.0, ring);
            }
        }
        let help = "1-9 go  ·  Shift+1-9 send window  ·  arrows or h j k l choose  ·  Enter go  ·  n new space  ·  Esc close";
        let hw = l.text_w(help, 14.0, true);
        look::text(&mut pm, l, help, mon.x as f32 + (mon.w as f32 - hw) / 2.0, (mon.y + mon.h) as f32 - 34.0, 14.0, Rgba(1.0, 1.0, 1.0, 0.6), true);
        ov.show_full(pm)?;

        let go = |i3: &mut I3, i: usize| -> Res<()> {
            match spaces.get(i) {
                Some(s) => i3.run(&format!("workspace \"{}\"", s.name.replace('"', "\\\""))),
                None => i3.run(&format!("workspace number {new_num}")),
            }
            .map(|_| ())
        };
        match ov.next_input()? {
            Input::Click { x, y, .. } => {
                let hit = (0..n).find(|&i| {
                    let (tx, ty) = at(i);
                    (x as f32) >= tx && (x as f32) <= tx + tw && (y as f32) >= ty && (y as f32) <= ty + th + cap
                });
                // switch first, then take the overlay away: its unmap must not hand focus
                // back to a window of the old workspace (focus_follows_mouse)
                if let Some(i) = hit {
                    go(&mut i3, i)?;
                }
                ov.release();
                return Ok(());
            }
            Input::Key(k) => {
                let ch = char::from_u32(k.sym).unwrap_or('\0');
                match k.sym {
                    sym::ESCAPE => break,
                    sym::RETURN | sym::KP_ENTER | sym::SPACE => {
                        go(&mut i3, sel)?;
                        ov.release();
                        return Ok(());
                    }
                    sym::LEFT => sel = (sel + n - 1) % n,
                    sym::RIGHT | sym::TAB => sel = (sel + 1) % n,
                    sym::UP => sel = sel.saturating_sub(cols),
                    sym::DOWN => sel = (sel + cols).min(n - 1),
                    _ => match ch {
                        'q' => break,
                        'h' => sel = (sel + n - 1) % n,
                        'l' => sel = (sel + 1) % n,
                        'k' => sel = sel.saturating_sub(cols),
                        'j' => sel = (sel + cols).min(n - 1),
                        'n' => {
                            go(&mut i3, n - 1)?;
                            ov.release();
                            return Ok(());
                        }
                        '0'..='9' => {
                            let num = if ch == '0' { 10 } else { ch as i64 - '0' as i64 };
                            let cmd = if k.shift {
                                format!("move container to workspace number {num}, workspace number {num}")
                            } else {
                                format!("workspace number {num}")
                            };
                            i3.run(&cmd)?;
                            ov.release();
                            return Ok(());
                        }
                        _ => {}
                    },
                }
            }
        }
    }
    ov.release();
    Ok(())
}
