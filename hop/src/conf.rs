//! What each gesture and hot corner does. Built-in defaults follow macOS; ~/.config/hop/hop.conf
//! overrides any line ("NAME  COMMAND", "none" turns one off, "i3 ..." is an i3 command).

use std::collections::HashMap;
use std::process::{Command, Stdio};

pub const DEFAULTS: &str = "\
# three fingers: Spaces and Mission Control (fingers left = the space on the right, as on a Mac)
swipe3-left    hop ws next
swipe3-right   hop ws prev
swipe3-up      hop spaces
swipe3-down    hop win
# four fingers: take the window along, Launchpad, Notification Centre
swipe4-left    hop ws next take
swipe4-right   hop ws prev take
swipe4-up      ~/.config/rofi/scripts/launcher.sh apps
swipe4-down    ~/.local/bin/loka-key notifications
# pinch with thumb and three fingers: Launchpad / show the desktop
pinch-in       ~/.config/rofi/scripts/launcher.sh apps
pinch-out      hop desktop
# hot corners (hold the pointer there for a tenth of a second)
corner-tl      hop spaces
corner-tr      ~/.local/bin/loka-key notifications
corner-bl      none
corner-br      hop desktop
";

/// HOP_DRY=1: report what would happen, change nothing (for trying the daemon on a live desktop)
pub fn dry() -> bool {
    std::env::var_os("HOP_DRY").is_some()
}

pub struct Conf {
    map: HashMap<String, String>,
}

fn parse(text: &str, map: &mut HashMap<String, String>) {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (k, v) = line.split_once(char::is_whitespace).unwrap_or((line, "none"));
        map.insert(k.to_owned(), v.trim().to_owned());
    }
}

impl Conf {
    pub fn load() -> Self {
        let mut map = HashMap::new();
        parse(DEFAULTS, &mut map);
        let home = std::env::var("HOME").unwrap_or_default();
        if let Ok(t) = std::fs::read_to_string(format!("{home}/.config/hop/hop.conf")) {
            parse(&t, &mut map);
        }
        Conf { map }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.map.get(name).map(String::as_str).filter(|v| *v != "none")
    }

    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// Run the action bound to `name`. Returns false when nothing is bound.
    pub fn fire(&self, name: &str) -> bool {
        let Some(cmd) = self.get(name) else { return false };
        if std::env::var_os("HOP_DEBUG").is_some() || dry() {
            eprintln!("hop: {name} -> {cmd}");
        }
        if dry() {
            return true;
        }
        if let Some(c) = cmd.strip_prefix("hop ws ") {
            // in this process, so the steps of one long swipe happen in order
            let mut a = c.split_whitespace();
            let by = if a.next() == Some("prev") { -1 } else { 1 };
            if let Err(e) = crate::spaces::step(by, a.next() == Some("take")) {
                eprintln!("hop: {e}");
            }
        } else if let Some(c) = cmd.strip_prefix("i3 ") {
            if let Ok(mut i3) = crate::i3::I3::connect() {
                let _ = i3.run(c);
            }
        } else {
            let home = std::env::var("HOME").unwrap_or_default();
            let cmd = cmd.replace("~/", &format!("{home}/"));
            let _ = Command::new("sh").args(["-c", &cmd]).stdin(Stdio::null()).spawn().map(|mut c| {
                // reap it without blocking the daemon
                std::thread::spawn(move || c.wait());
            });
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_lines_override_and_none_disables() {
        let mut m = HashMap::new();
        parse(DEFAULTS, &mut m);
        parse("swipe3-up  i3 workspace 1\ncorner-tl none\n", &mut m);
        let c = Conf { map: m };
        assert_eq!(c.get("swipe3-up"), Some("i3 workspace 1"));
        assert_eq!(c.get("corner-tl"), None);
        assert_eq!(c.get("swipe3-left"), Some("hop ws next"));
    }
}
