//! `hop pointer` and `hop pick`: the mouse from the keyboard.
//!
//! 1. Cells: the screen is cut into cells of about 80 px, each with two letters (row, column).
//!    Type them and the pointer jumps to that cell. Space starts from where the pointer is.
//! 2. Fine: twelve letters laid out like the left hand (q w e r / a s d f / z x c v) split the
//!    cell; one of them puts the pointer on that part. h j k l nudge it (Shift: further).
//!    Enter clicks, Shift+Enter right-clicks, m middle, 2 double, b holds the button for a drag
//!    (pick the target, Enter lets go), Ctrl+h j k l scroll, Tab leaves the pointer there.
//!    In `hop pick`, Enter copies the colour under the pointer instead.

use crate::overlay::{Chip, Key, Monitor, Overlay, sym};
use crate::{ALPHABET, notify};

const SUB: [&str; 3] = ["qwer", "asdf", "zxcv"];

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Pointer,
    Pick,
}

struct Cell {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: String,
}

fn cells(mons: &[Monitor]) -> Vec<Cell> {
    let a: Vec<char> = ALPHABET.chars().collect();
    let mut size = 80.0f32;
    loop {
        let rows: usize = mons.iter().map(|m| (m.h as f32 / size).round().max(1.0) as usize).sum();
        let cols = mons.iter().map(|m| (m.w as f32 / size).round().max(1.0) as usize).max().unwrap_or(1);
        if rows <= a.len() && cols <= a.len() {
            break;
        }
        size += 8.0;
    }
    let mut out = Vec::new();
    let mut row0 = 0;
    for m in mons {
        let rows = (m.h as f32 / size).round().max(1.0) as usize;
        let cols = (m.w as f32 / size).round().max(1.0) as usize;
        let (cw, ch) = (m.w as f32 / cols as f32, m.h as f32 / rows as f32);
        for r in 0..rows {
            for c in 0..cols {
                out.push(Cell {
                    x: m.x as f32 + c as f32 * cw,
                    y: m.y as f32 + r as f32 * ch,
                    w: cw,
                    h: ch,
                    label: format!("{}{}", a[row0 + r], a[c]),
                });
            }
        }
        row0 += rows;
    }
    out
}

enum Stage {
    Cells(String),
    Fine { x: f32, y: f32, w: f32, h: f32, split: bool },
}

fn help(mode: Mode, drag: bool) -> &'static str {
    match (mode, drag) {
        (Mode::Pick, _) => "Enter copy colour · hjkl nudge · Backspace back · Esc quit",
        (_, true) => "Enter drop · hjkl nudge · Backspace other cell · Esc cancel",
        _ => "Enter click · Shift+Enter right · m middle · 2 double · b drag · hjkl nudge · Ctrl+hjkl scroll · Tab stay",
    }
}

pub fn run(mode: Mode) -> Result<(), Box<dyn std::error::Error>> {
    let mut ov = Overlay::new()?;
    let mons = ov.monitors();
    let grid = cells(&mons);
    ov.grab()?;
    let mut stage = Stage::Cells(String::new());
    let mut drag = false;
    let finish = |ov: &mut Overlay, drag: bool| {
        ov.release();
        if drag {
            ov.button(1, false);
        }
    };
    loop {
        // draw
        let chips: Vec<Chip> = match &stage {
            Stage::Cells(typed) => grid
                .iter()
                .filter(|c| c.label.starts_with(typed.as_str()))
                .map(|c| Chip { cx: c.x + c.w / 2.0, cy: c.y + c.h / 2.0, label: c.label.to_uppercase(), typed: typed.len(), caption: None, size: 15.0 })
                .collect(),
            Stage::Fine { x, y, w, h, split } => {
                let mut v = Vec::new();
                if *split {
                    for (r, row) in SUB.iter().enumerate() {
                        for (c, ch) in row.chars().enumerate() {
                            v.push(Chip {
                                cx: x + (c as f32 + 0.5) * w / 4.0,
                                cy: y + (r as f32 + 0.5) * h / 3.0,
                                label: ch.to_uppercase().to_string(),
                                typed: 0,
                                caption: None,
                                size: 11.0,
                            });
                        }
                    }
                }
                let m = mons.iter().find(|m| (m.x as f32..(m.x + m.w) as f32).contains(x)).copied().unwrap_or(mons[0]);
                let below = y + h + 34.0 < (m.y + m.h) as f32;
                v.push(Chip {
                    cx: (x + w / 2.0).clamp(m.x as f32 + 480.0, (m.x + m.w) as f32 - 480.0),
                    cy: if below { y + h + 30.0 } else { y - 30.0 },
                    label: match (mode, drag) {
                        (Mode::Pick, _) => "PICK".into(),
                        (_, true) => "DRAG".into(),
                        _ => "CLICK".into(),
                    },
                    typed: 0,
                    caption: Some(help(mode, drag).into()),
                    size: 13.0,
                });
                v
            }
        };
        ov.show(&chips)?;

        // react
        let Key { sym: s, shift, ctrl } = ov.next_key()?;
        if s == sym::ESCAPE {
            finish(&mut ov, drag);
            return Ok(());
        }
        match &mut stage {
            Stage::Cells(typed) => match s {
                sym::BACKSPACE => {
                    if typed.pop().is_none() {
                        finish(&mut ov, drag);
                        return Ok(());
                    }
                }
                sym::SPACE => {
                    let (px, py) = ov.pointer();
                    let (w, h) = (grid[0].w, grid[0].h);
                    stage = Stage::Fine { x: px as f32 - w / 2.0, y: py as f32 - h / 2.0, w, h, split: true };
                }
                0x61..=0x7a => {
                    typed.push(s as u8 as char);
                    let hits: Vec<&Cell> = grid.iter().filter(|c| c.label.starts_with(typed.as_str())).collect();
                    if hits.is_empty() {
                        typed.pop();
                    } else if hits.len() == 1 && hits[0].label == *typed {
                        let c = hits[0];
                        ov.warp((c.x + c.w / 2.0) as i32, (c.y + c.h / 2.0) as i32);
                        stage = Stage::Fine { x: c.x, y: c.y, w: c.w, h: c.h, split: true };
                    }
                }
                _ => {}
            },
            Stage::Fine { x, y, w, h, split } => {
                let (px, py) = ov.pointer();
                let step = if shift { 40 } else { 5 };
                let ch = char::from_u32(s).unwrap_or('\0');
                if ctrl && "hjkl".contains(ch) {
                    // wheel: 4 up, 5 down, 6 left, 7 right
                    let b = match ch { 'k' => 4, 'j' => 5, 'h' => 6, _ => 7 };
                    ov.click(b, 1);
                    continue;
                }
                match s {
                    sym::RETURN | sym::KP_ENTER | sym::SPACE => {
                        if mode == Mode::Pick {
                            let c = ov.sample(px, py);
                            ov.release();
                            if let Some(c) = c {
                                let hex = format!("#{:02x}{:02x}{:02x}", (c.0 * 255.0).round() as u8, (c.1 * 255.0).round() as u8, (c.2 * 255.0).round() as u8);
                                crate::copy(&hex);
                                notify("Colour copied", &format!("{hex}  ·  rgb({}, {}, {})", (c.0 * 255.0).round(), (c.1 * 255.0).round(), (c.2 * 255.0).round()), "outcome-success");
                                println!("{hex}");
                            }
                            return Ok(());
                        }
                        ov.release();
                        if drag {
                            ov.button(1, false);
                        } else {
                            ov.click(if shift { 3 } else { 1 }, 1);
                        }
                        return Ok(());
                    }
                    sym::TAB => {
                        finish(&mut ov, drag);
                        return Ok(());
                    }
                    sym::BACKSPACE => stage = Stage::Cells(String::new()),
                    sym::LEFT => ov.warp(px - step, py),
                    sym::RIGHT => ov.warp(px + step, py),
                    sym::UP => ov.warp(px, py - step),
                    sym::DOWN => ov.warp(px, py + step),
                    _ => match ch {
                        'h' => ov.warp(px - step, py),
                        'l' => ov.warp(px + step, py),
                        'k' => ov.warp(px, py - step),
                        'j' => ov.warp(px, py + step),
                        'g' => stage = Stage::Cells(String::new()),
                        'm' if mode == Mode::Pointer && !drag => {
                            ov.release();
                            ov.click(2, 1);
                            return Ok(());
                        }
                        '2' if mode == Mode::Pointer && !drag => {
                            ov.release();
                            ov.click(1, 2);
                            return Ok(());
                        }
                        'b' if mode == Mode::Pointer && !drag => {
                            ov.button(1, true);
                            drag = true;
                            stage = Stage::Cells(String::new());
                        }
                        _ => {
                            if let Some((r, c)) = SUB.iter().enumerate().find_map(|(r, row)| row.find(ch).map(|c| (r, c)))
                                && *split {
                                    let (sw, sh) = (*w / 4.0, *h / 3.0);
                                    let (nx, ny) = (*x + c as f32 * sw, *y + r as f32 * sh);
                                    ov.warp((nx + sw / 2.0) as i32, (ny + sh / 2.0) as i32);
                                    *split = false;
                                }
                        }
                    },
                }
            }
        }
    }
}
