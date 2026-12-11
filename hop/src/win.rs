//! `hop win`: a letter on every window you can see (and on every hidden tab); type it to go there.
//! Shift on the last letter swaps the focused window with that one instead.

use serde_json::Value;

use crate::i3::{self, I3, R};
use crate::overlay::{Chip, Overlay, sym};
use crate::ALPHABET;

struct Target {
    id: i64,
    at: R,
    tab: bool,
    name: String,
}

fn leaf_of(mut n: &Value) -> &Value {
    // follow the focus order down to the window the container would show
    while n["window"].is_null() {
        let Some(first) = n["focus"].as_array().and_then(|f| f.first()).and_then(Value::as_i64) else { break };
        let Some(next) = n["nodes"].as_array().into_iter().chain(n["floating_nodes"].as_array()).flatten().find(|k| k["id"].as_i64() == Some(first)) else {
            break;
        };
        n = next;
    }
    n
}

fn name(n: &Value) -> String {
    let class = n["window_properties"]["class"].as_str().unwrap_or("");
    let s = if class.is_empty() { n["name"].as_str().unwrap_or("") } else { class };
    let s: String = s.chars().take(18).collect();
    s.to_lowercase()
}

fn collect(n: &Value, out: &mut Vec<Target>) {
    if !n["window"].is_null() {
        let r = i3::rect(&n["rect"]);
        if r.w > 0 && r.h > 0 {
            out.push(Target { id: n["id"].as_i64().unwrap_or(0), at: r, tab: false, name: name(n) });
        }
        return;
    }
    let layout = n["layout"].as_str().unwrap_or("");
    let kids = n["nodes"].as_array().cloned().unwrap_or_default();
    if layout == "tabbed" || layout == "stacked" {
        let shown = n["focus"].as_array().and_then(|f| f.iter().filter_map(Value::as_i64).find(|id| kids.iter().any(|k| k["id"].as_i64() == Some(*id))));
        let pr = i3::rect(&n["rect"]);
        for k in &kids {
            if k["id"].as_i64() == shown {
                collect(k, out);
            } else {
                let d = i3::rect(&k["deco_rect"]);
                let leaf = leaf_of(k);
                if d.w > 0 && d.h > 0 {
                    let at = R { x: pr.x + d.x, y: pr.y + d.y, w: d.w, h: d.h };
                    out.push(Target { id: leaf["id"].as_i64().unwrap_or(0), at, tab: true, name: name(leaf) });
                }
            }
        }
    } else {
        for k in &kids {
            collect(k, out);
        }
    }
    if let Some(fl) = n["floating_nodes"].as_array() {
        for k in fl {
            collect(k, out);
        }
    }
}

pub fn labels(n: usize) -> Vec<String> {
    let a: Vec<char> = ALPHABET.chars().collect();
    if n <= a.len() {
        a.iter().take(n).map(|c| c.to_string()).collect()
    } else {
        (0..n).map(|i| format!("{}{}", a[(i / a.len()) % a.len()], a[i % a.len()])).collect()
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut i3 = I3::connect()?;
    let visible: Vec<String> = i3
        .ask(i3::GET_WORKSPACES, "")?
        .as_array()
        .map(|a| a.iter().filter(|w| w["visible"].as_bool() == Some(true)).filter_map(|w| w["name"].as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    let tree = i3.ask(i3::GET_TREE, "")?;
    let mut targets = Vec::new();
    i3::walk(&tree, None, &mut |n, _| {
        if n["type"].as_str() == Some("workspace") && n["name"].as_str().is_some_and(|s| visible.iter().any(|v| v == s)) {
            // a fullscreen window hides the rest of its workspace
            let mut full = None;
            i3::walk(n, None, &mut |m, _| {
                if m["fullscreen_mode"].as_i64() == Some(1) && !m["window"].is_null() {
                    full = Some(m);
                }
            });
            match full {
                Some(f) => collect(f, &mut targets),
                None => collect(n, &mut targets),
            }
        }
    });
    if targets.is_empty() {
        return Ok(());
    }
    // reading order, so the home-row letters land top left
    targets.sort_by_key(|t| (t.at.y / 200, t.at.x, t.at.y));
    let labels = labels(targets.len());
    let mut ov = Overlay::new()?;
    ov.grab()?;
    let mut typed = String::new();
    loop {
        let chips: Vec<Chip> = targets
            .iter()
            .zip(&labels)
            .filter(|(_, l)| l.starts_with(&typed))
            .map(|(t, l)| Chip {
                cx: (t.at.x + t.at.w / 2) as f32,
                cy: (t.at.y + t.at.h / 2) as f32,
                label: l.to_uppercase(),
                typed: typed.chars().count(),
                caption: Some(t.name.clone()),
                size: if t.tab { 18.0 } else { 30.0 },
            })
            .collect();
        ov.show(&chips)?;
        let k = ov.next_key()?;
        match k.sym {
            sym::ESCAPE => break,
            sym::BACKSPACE
                if typed.pop().is_none() => {
                    break;
                }
            s @ 0x61..=0x7a => {
                typed.push(s as u8 as char);
                let hits: Vec<usize> = labels.iter().enumerate().filter(|(_, l)| l.starts_with(&typed)).map(|(i, _)| i).collect();
                if hits.is_empty() {
                    typed.pop();
                } else if hits.len() == 1 && labels[hits[0]] == typed {
                    ov.release();
                    let id = targets[hits[0]].id;
                    let cmd = if k.shift { format!("swap container with con_id {id}") } else { format!("[con_id={id}] focus") };
                    i3.run(&cmd)?;
                    return Ok(());
                }
            }
            _ => {}
        }
    }
    ov.release();
    Ok(())
}
