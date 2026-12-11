//! `hop tile`: the next window opens along the longer side of the focused one, so tiles stay
//! close to square without Super+V. Off: `hop tile off` (kept in ~/.local/state/hop/tile).
//! The work happens in `hop daemon`.

use std::path::PathBuf;

use serde_json::Value;

use crate::i3;
use crate::notify;

fn state() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/state/hop/tile")
}

pub fn enabled() -> bool {
    std::fs::read_to_string(state()).map(|s| s.trim() != "off").unwrap_or(true)
}

fn set(on: bool) -> std::io::Result<()> {
    let p = state();
    std::fs::create_dir_all(p.parent().unwrap())?;
    std::fs::write(p, if on { "on\n" } else { "off\n" })
}

/// The split the focused window should have, or None when tiling does not apply to it.
pub fn wanted(tree: &Value) -> Option<(&'static str, &'static str)> {
    let mut found: Option<(&Value, Option<&Value>)> = None;
    i3::walk(tree, None, &mut |n, p| {
        if n["focused"].as_bool() == Some(true) && !n["window"].is_null() {
            found = Some((n, p));
        }
    });
    let (con, parent) = found?;
    let parent = parent?;
    let floating = con["floating"].as_str().unwrap_or("").ends_with("_on") || parent["type"].as_str() == Some("floating_con");
    let layout = parent["layout"].as_str().unwrap_or("");
    if floating || con["fullscreen_mode"].as_i64().unwrap_or(0) != 0 || layout == "tabbed" || layout == "stacked" {
        return None;
    }
    let r = i3::rect(&con["rect"]);
    let (want, cmd) = if r.h > r.w { ("splitv", "split v") } else { ("splith", "split h") };
    (want != layout).then_some((want, cmd))
}

pub fn run(arg: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    match arg.unwrap_or("status") {
        "on" => set(true)?,
        "off" => set(false)?,
        "toggle" => {
            let on = !enabled();
            set(on)?;
            notify("Autotile", if on { "on: new windows split along the longer side" } else { "off: Super+V and Super+Shift+V choose the split" }, if on { "button-toggle-on" } else { "button-toggle-off" });
        }
        "status" => println!("{}", if enabled() { "on" } else { "off" }),
        "daemon" => return crate::daemon::run(),
        other => return Err(format!("hop tile: unknown '{other}' (on, off, toggle, status)").into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tree(w: i64, h: i64, layout: &str, floating: &str) -> Value {
        json!({"id": 1, "type": "root", "nodes": [{"id": 2, "type": "workspace", "layout": layout,
            "nodes": [{"id": 3, "window": 42, "focused": true, "floating": floating, "fullscreen_mode": 0,
                       "rect": {"x": 0, "y": 0, "width": w, "height": h}}]}]})
    }

    #[test]
    fn wide_window_splits_beside() {
        assert_eq!(wanted(&tree(1600, 900, "splitv", "auto_off")), Some(("splith", "split h")));
    }

    #[test]
    fn tall_window_splits_below() {
        assert_eq!(wanted(&tree(800, 1000, "splith", "auto_off")), Some(("splitv", "split v")));
    }

    #[test]
    fn nothing_when_layout_already_right() {
        assert_eq!(wanted(&tree(1600, 900, "splith", "auto_off")), None);
    }

    #[test]
    fn tabs_and_floating_are_left_alone() {
        assert_eq!(wanted(&tree(1600, 900, "tabbed", "auto_off")), None);
        assert_eq!(wanted(&tree(1600, 900, "splitv", "user_on")), None);
    }
}
