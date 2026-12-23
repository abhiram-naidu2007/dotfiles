//! Workspaces and the focused window from niri's IPC (the `niri msg -j event-stream` protocol).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The focused window, for the bar's title and the window page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Focus {
    pub title: String,
    pub class: String,
    pub fullscreen: bool,
    /// niri's window id, geometry and floating state.
    pub window: i64,
    pub rect: (i64, i64, i64, i64),
    pub floating: bool,
}

/// What a batch of events changed.
#[derive(Default)]
pub struct Change {
    pub workspaces: bool,
    pub focus: bool,
    /// Windows opened since the last batch: (window id, workspace index, app id, title).
    pub opened: Vec<(u64, i32, String, String)>,
}

pub struct Niri {
    path: String,
    ev: Option<UnixStream>,
    buf: Vec<u8>,
    retry_at: Instant,
    workspaces: HashMap<u64, Value>,
    windows: HashMap<u64, Value>,
    outputs: HashMap<String, (i64, i64)>,
    focused: Option<u64>,
    /// The first window list has come: later windows are new ones.
    seeded: bool,
    /// Screen size, to tell a fullscreen window.
    pub screen: (i64, i64),
}

fn id(v: &Value) -> Option<u64> {
    v.as_u64()
}

impl Niri {
    pub fn new(path: String) -> Self {
        let mut n = Self {
            path,
            ev: None,
            buf: Vec::new(),
            retry_at: Instant::now(),
            workspaces: HashMap::new(),
            windows: HashMap::new(),
            outputs: HashMap::new(),
            focused: None,
            seeded: false,
            screen: (0, 0),
        };
        n.connect();
        n
    }

    pub fn connected(&self) -> bool {
        self.ev.is_some()
    }

    pub fn connect(&mut self) -> bool {
        let ok = (|| -> std::io::Result<UnixStream> {
            let mut s = UnixStream::connect(&self.path)?;
            s.set_read_timeout(Some(Duration::from_secs(2)))?;
            s.write_all(b"\"EventStream\"\n")?;
            // the reply line, then events, one JSON object per line
            let mut line = Vec::new();
            let mut b = [0u8; 1];
            while s.read(&mut b)? == 1 && b[0] != b'\n' {
                line.push(b[0]);
            }
            let v: Value = serde_json::from_slice(&line).unwrap_or(Value::Null);
            if v.get("Ok").is_none() {
                return Err(std::io::Error::other("niri refused the event stream"));
            }
            s.set_nonblocking(true)?;
            Ok(s)
        })();
        match ok {
            Ok(s) => {
                self.ev = Some(s);
                self.buf.clear();
                self.seeded = false;
                self.refresh_outputs();
                true
            }
            Err(_) => {
                self.retry_at = Instant::now() + Duration::from_millis(500);
                false
            }
        }
    }

    pub fn retry_due(&self, now: Instant) -> Option<Instant> {
        (!self.connected()).then_some(self.retry_at.max(now))
    }

    pub fn fd(&self) -> Option<BorrowedFd<'_>> {
        self.ev.as_ref().map(|s| s.as_fd())
    }

    /// Read what niri sent and fold it into the state.
    pub fn read_events(&mut self) -> Change {
        let mut c = Change::default();
        let Some(s) = self.ev.as_mut() else { return c };
        let mut tmp = [0u8; 16384];
        loop {
            match s.read(&mut tmp) {
                Ok(0) => {
                    self.ev = None;
                    self.retry_at = Instant::now() + Duration::from_millis(300);
                    break;
                }
                Ok(n) => self.buf.extend_from_slice(&tmp[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    self.ev = None;
                    self.retry_at = Instant::now() + Duration::from_millis(300);
                    break;
                }
            }
        }
        while let Some(i) = self.buf.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = self.buf.drain(..=i).collect();
            if let Ok(v) = serde_json::from_slice::<Value>(&line) {
                self.apply(&v, &mut c);
            }
        }
        c
    }

    pub fn apply(&mut self, v: &Value, c: &mut Change) {
        let Some((kind, e)) = v.as_object().and_then(|o| o.iter().next()) else { return };
        match kind.as_str() {
            "WorkspacesChanged" => {
                self.workspaces = e["workspaces"].as_array().into_iter().flatten().filter_map(|w| Some((id(&w["id"])?, w.clone()))).collect();
                c.workspaces = true;
            }
            "WorkspaceActivated" => {
                let Some(wid) = id(&e["id"]) else { return };
                let out = self.workspaces.get(&wid).map(|w| w["output"].clone()).unwrap_or(Value::Null);
                let focused = e["focused"].as_bool() == Some(true);
                for (k, w) in self.workspaces.iter_mut() {
                    if w["output"] == out {
                        w["is_active"] = json!(*k == wid);
                    }
                    if focused {
                        w["is_focused"] = json!(*k == wid);
                    }
                }
                c.workspaces = true;
            }
            "WorkspaceActiveWindowChanged" => {
                if let Some(w) = id(&e["workspace_id"]).and_then(|k| self.workspaces.get_mut(&k)) {
                    w["active_window_id"] = e["active_window_id"].clone();
                }
                c.workspaces = true;
            }
            "WorkspaceUrgencyChanged" => {
                if let Some(w) = id(&e["id"]).and_then(|k| self.workspaces.get_mut(&k)) {
                    w["is_urgent"] = e["urgent"].clone();
                }
                c.workspaces = true;
            }
            "WindowsChanged" => {
                self.windows = e["windows"].as_array().into_iter().flatten().filter_map(|w| Some((id(&w["id"])?, w.clone()))).collect();
                self.focused = self.windows.iter().find(|(_, w)| w["is_focused"].as_bool() == Some(true)).map(|(k, _)| *k);
                self.seeded = true;
                c.focus = true;
                c.workspaces = true;
            }
            "WindowOpenedOrChanged" => {
                let w = &e["window"];
                let Some(wid) = id(&w["id"]) else { return };
                if self.seeded && !self.windows.contains_key(&wid) {
                    let ws = id(&w["workspace_id"]).and_then(|k| self.workspaces.get(&k)).and_then(|x| x["idx"].as_i64()).unwrap_or(-1);
                    let s = |k: &str| w[k].as_str().unwrap_or_default().to_owned();
                    c.opened.push((wid, ws as i32, s("app_id"), s("title")));
                }
                if w["is_focused"].as_bool() == Some(true) {
                    self.focused = Some(wid);
                    for x in self.windows.values_mut() {
                        x["is_focused"] = json!(false);
                    }
                }
                self.windows.insert(wid, w.clone());
                c.focus = true;
                c.workspaces = true;
            }
            "WindowClosed" => {
                if let Some(wid) = id(&e["id"]) {
                    self.windows.remove(&wid);
                    if self.focused == Some(wid) {
                        self.focused = None;
                    }
                }
                c.focus = true;
                c.workspaces = true;
            }
            "WindowFocusChanged" => {
                self.focused = id(&e["id"]);
                for (k, x) in self.windows.iter_mut() {
                    x["is_focused"] = json!(Some(*k) == self.focused);
                }
                c.focus = true;
            }
            "WindowUrgencyChanged" => {
                if let Some(w) = id(&e["id"]).and_then(|k| self.windows.get_mut(&k)) {
                    w["is_urgent"] = e["urgent"].clone();
                }
                c.workspaces = true;
            }
            "WindowLayoutsChanged" => {
                for ch in e["changes"].as_array().into_iter().flatten() {
                    if let (Some(wid), l) = (id(&ch[0]), &ch[1])
                        && let Some(w) = self.windows.get_mut(&wid)
                    {
                        w["layout"] = l.clone();
                        c.focus |= self.focused == Some(wid);
                    }
                }
            }
            "ConfigLoaded" if e["failed"].as_bool() != Some(true) => {
                self.refresh_outputs();
            }
            _ => {}
        }
    }

    /// Workspace numbers on the focused screen (those with windows, and the focused one),
    /// the focused one, and the urgent ones: as I3::workspaces.
    pub fn workspaces(&self) -> (Vec<i32>, i32, Vec<i32>) {
        let out = self.workspaces.values().find(|w| w["is_focused"].as_bool() == Some(true)).map(|w| w["output"].clone());
        self.list(out, "is_focused")
    }

    pub fn workspaces_on(&self, output: &str) -> (Vec<i32>, i32, Vec<i32>) {
        self.list(Some(json!(output)), "is_active")
    }

    pub fn focus_on(&self, output: &str) -> Focus {
        let win = self.workspaces.values().find(|w| w["output"] == output && w["is_active"].as_bool() == Some(true)).and_then(|w| id(&w["active_window_id"]));
        self.window(win)
    }

    fn list(&self, out: Option<Value>, current: &str) -> (Vec<i32>, i32, Vec<i32>) {
        let here: Vec<&Value> = self.workspaces.values().filter(|w| out.as_ref().is_none_or(|o| w["output"] == *o)).collect();
        let idx = |w: &Value| w["idx"].as_i64().unwrap_or(-1) as i32;
        let urgent_win = |wid: u64| self.windows.values().any(|x| id(&x["workspace_id"]) == Some(wid) && x["is_urgent"].as_bool() == Some(true));
        let urgent: Vec<i32> = here
            .iter()
            .filter(|w| w["is_urgent"].as_bool() == Some(true) || id(&w["id"]).is_some_and(urgent_win))
            .map(|w| idx(w))
            .collect();
        let focused = here.iter().find(|w| w[current].as_bool() == Some(true)).map_or(-1, |w| idx(w));
        let mut nums: Vec<i32> = here
            .iter()
            .filter(|w| !w["active_window_id"].is_null() || w[current].as_bool() == Some(true) || urgent.contains(&idx(w)))
            .map(|w| idx(w))
            .collect();
        nums.sort_unstable();
        nums.dedup();
        (nums, focused, urgent)
    }

    fn refresh_outputs(&mut self) {
        let Ok(v) = request(&self.path, &json!("Outputs")) else { return };
        let Some(map) = v["Ok"]["Outputs"].as_object() else { return };
        self.outputs.clear();
        for (name, o) in map {
            let l = &o["logical"];
            if let (Some(w), Some(h)) = (l["width"].as_i64(), l["height"].as_i64())
                && w > 0
                && h > 0
            {
                self.outputs.insert(name.clone(), (w, h));
            }
        }
    }

    /// Screen size of the output holding `w`, falling back to `self.screen`.
    fn output_of(&self, w: &Value) -> (i64, i64) {
        id(&w["workspace_id"])
            .and_then(|wid| self.workspaces.get(&wid))
            .and_then(|ws| ws["output"].as_str())
            .and_then(|name| self.outputs.get(name).copied())
            .unwrap_or(self.screen)
    }

    pub fn focus(&self) -> Focus {
        self.window(self.focused)
    }

    fn window(&self, win: Option<u64>) -> Focus {
        let Some(w) = win.and_then(|k| self.windows.get(&k)) else { return Focus::default() };
        let l = &w["layout"];
        let (ww, wh) = (l["window_size"][0].as_i64().unwrap_or(0), l["window_size"][1].as_i64().unwrap_or(0));
        let (x, y) = (l["tile_pos_in_workspace_view"][0].as_f64().unwrap_or(0.0), l["tile_pos_in_workspace_view"][1].as_f64().unwrap_or(0.0));
        let scr = self.output_of(w);
        Focus {
            title: w["title"].as_str().unwrap_or_default().to_owned(),
            class: w["app_id"].as_str().unwrap_or_default().to_owned(),
            // niri does not say "fullscreen": a window as large as its output is
            fullscreen: scr.0 > 0 && ww >= scr.0 && wh >= scr.1,
            window: id(&w["id"]).unwrap_or(0) as i64,
            rect: (x as i64, y as i64, ww, wh),
            floating: w["is_floating"].as_bool().unwrap_or(false),
        }
    }

    /// Ask niri to do something for the bar and the pages.
    pub fn act(&self, a: Action) {
        let action = match a {
            Action::Workspace(n) => json!({"FocusWorkspace": {"reference": {"Index": n}}}),
            Action::WorkspaceOn(out, n) => {
                let ws = self.workspaces.values().find(|w| w["output"] == *out && w["idx"].as_u64() == Some(n as u64));
                let Some(wid) = ws.and_then(|w| id(&w["id"])) else { return };
                json!({"FocusWorkspace": {"reference": {"Id": wid}}})
            }
            Action::Spawn(c) => json!({"Spawn": {"command": ["sh", "-c", c]}}),
            Action::FocusWindow(id) => json!({"FocusWindow": {"id": id}}),
            Action::Quit => json!({"Quit": {"skip_confirmation": true}}),
        };
        let _ = request(&self.path, &json!({ "Action": action }));
    }
}

/// What the bar and the pages can ask niri for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Go to workspace n (its index, from 1).
    Workspace(u8),
    WorkspaceOn(String, u8),
    /// Run a shell command line (so `~` and `$HOME` expand).
    Spawn(String),
    FocusWindow(u64),
    /// Leave the session.
    Quit,
}

/// Pixels per inch of the built-in screen (else the first), in niri's logical pixels: its width
/// over the size the screen reports (EDID). Those are whole millimetres, so the answer is only
/// good to about 1 %: rounded to a multiple of 4 (a 340 mm wide 1920 px panel: 144).
pub fn panel_ppi(path: &str) -> Option<f32> {
    let v = request(path, &json!("Outputs")).ok()?;
    let map = v["Ok"]["Outputs"].as_object()?;
    let mut names: Vec<&String> = map.keys().collect();
    names.sort_by_key(|n| (!n.starts_with("eDP"), n.as_str()));
    let o = &map[*names.first()?];
    let (px, mm) = (o["logical"]["width"].as_f64()?, o["physical_size"][0].as_f64()?);
    (mm > 50.0).then(|| ((px / (mm / 25.4) / 4.0).round() * 4.0) as f32)
}

/// One request on its own connection; niri's reply.
fn request(path: &str, req: &Value) -> std::io::Result<Value> {
    let mut s = UnixStream::connect(path)?;
    s.set_read_timeout(Some(Duration::from_secs(1)))?;
    s.set_write_timeout(Some(Duration::from_secs(1)))?;
    s.write_all(format!("{req}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line)?;
    Ok(serde_json::from_str(&line).unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn niri() -> Niri {
        Niri {
            path: String::new(),
            ev: None,
            buf: Vec::new(),
            retry_at: Instant::now(),
            workspaces: HashMap::new(),
            windows: HashMap::new(),
            outputs: HashMap::new(),
            focused: None,
            seeded: false,
            screen: (1920, 1080),
        }
    }

    #[test]
    fn events_fold_into_state() {
        let mut n = niri();
        let mut c = Change::default();
        let ws = |id: u64, idx: u8, focused: bool, win: Option<u64>| {
            json!({"id": id, "idx": idx, "name": null, "output": "eDP-1", "is_urgent": false, "is_active": focused, "is_focused": focused, "active_window_id": win})
        };
        n.apply(&json!({"WorkspacesChanged": {"workspaces": [ws(1, 1, true, Some(10)), ws(2, 2, false, Some(11)), ws(3, 3, false, None)]}}), &mut c);
        let win = |id: u64, wsid: u64, f: bool, w: i64| json!({"id": id, "title": "t", "app_id": "foot", "workspace_id": wsid, "is_focused": f, "is_floating": false, "is_urgent": false, "layout": {"window_size": [w, 500]}});
        n.apply(&json!({"WindowsChanged": {"windows": [win(10, 1, true, 900), win(11, 2, false, 900)]}}), &mut c);
        assert_eq!(n.workspaces(), (vec![1, 2], 1, vec![]));
        assert_eq!(n.focus().class, "foot");
        assert!(c.opened.is_empty());

        n.apply(&json!({"WorkspaceActivated": {"id": 3, "focused": true}}), &mut c);
        assert_eq!(n.workspaces(), (vec![1, 2, 3], 3, vec![]));

        n.apply(&json!({"WindowOpenedOrChanged": {"window": win(12, 3, true, 1920)}}), &mut c);
        assert_eq!(c.opened.len(), 1);
        assert_eq!(c.opened[0].1, 3);
        assert_eq!(n.focus().window, 12);

        n.apply(&json!({"WindowLayoutsChanged": {"changes": [[12, {"window_size": [1920, 1080]}]]}}), &mut c);
        assert!(n.focus().fullscreen);

        // secondary 1280x800 output is detected independently from self.screen
        n.outputs.insert("HDMI-A-1".into(), (1280, 800));
        n.apply(&json!({"WorkspacesChanged": {"workspaces": [ws(1, 1, true, Some(10)), {"id": 4, "idx": 1, "name": null, "output": "HDMI-A-1", "is_urgent": false, "is_active": true, "is_focused": true, "active_window_id": Some(13)}]}}), &mut c);
        n.apply(&json!({"WindowOpenedOrChanged": {"window": win(13, 4, true, 1280)}}), &mut c);
        n.apply(&json!({"WindowLayoutsChanged": {"changes": [[13, {"window_size": [1280, 800]}]]}}), &mut c);
        assert!(n.focus().fullscreen);

        n.apply(&json!({"WindowClosed": {"id": 12}}), &mut c);
        n.apply(&json!({"WindowClosed": {"id": 13}}), &mut c);
        assert_eq!(n.focus(), Focus::default());
    }
}
