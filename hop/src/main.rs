//! hop: reach anything on the screen from the keyboard.
//!
//!   hop win                letters on every visible window and tab; type one to go there (Shift: swap)
//!   hop pointer            move and click the mouse from the keyboard
//!   hop pick               copy the colour of any pixel
//!   hop spaces             Mission Control: every workspace as a picture
//!   hop desktop            show the desktop; again goes back
//!   hop tile [on|off|toggle|status]   new windows split along the longer side
//!   hop daemon             gestures, hot corners, autotiling, workspace pictures (start once per login)

mod conf;
mod daemon;
mod grid;
mod i3;
mod look;
mod motion;
mod overlay;
mod spaces;
mod tile;
mod win;

use std::io::Write;
use std::process::{Command, Stdio};

/// Hint letters, the most comfortable first: home row, then the rows above and below.
pub const ALPHABET: &str = "asdfjklghqweruiopzxcvbnmty";

/// A notification with loka's sound for it (a freedesktop sound name: outcome-success, ...).
pub fn notify(title: &str, body: &str, sound: &str) {
    let hint = format!("string:sound-name:{sound}");
    let _ = Command::new("notify-send").args(["-a", "hop", "-t", "2500", "-h", &hint, title, body]).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

pub fn copy(s: &str) {
    if let Ok(mut c) = Command::new("xclip").args(["-selection", "clipboard"]).stdin(Stdio::piped()).spawn()
        && let Some(mut i) = c.stdin.take() {
            let _ = i.write_all(s.as_bytes());
        }
        // xclip stays alive to serve the selection; do not wait for it
}

const USAGE: &str = "usage: hop win | pointer | pick | spaces | desktop | ws next|prev [take] | tile [on|off|toggle|status] | daemon";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("win") => win::run(),
        Some("pointer") | Some("grid") => grid::run(grid::Mode::Pointer),
        Some("pick") => grid::run(grid::Mode::Pick),
        Some("tile") => tile::run(args.get(1).map(String::as_str)),
        Some("spaces") => spaces::run(),
        Some("desktop") => spaces::desktop(),
        Some("ws") => match args.get(1).map(String::as_str) {
            Some(d @ ("next" | "prev")) => spaces::step(if d == "next" { 1 } else { -1 }, args.get(2).is_some_and(|a| a == "take")),
            _ => Err(USAGE.into()),
        },
        Some("daemon") => daemon::run(),
        Some("-h") | Some("--help") | Some("help") => {
            println!("{USAGE}");
            Ok(())
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    if let Err(e) = r {
        eprintln!("hop: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn alphabet_has_26_distinct_letters() {
        let mut v: Vec<char> = super::ALPHABET.chars().collect();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), 26);
    }

    #[test]
    fn labels_are_unique_and_prefix_free() {
        for n in [1, 5, 26, 27, 100, 600] {
            let l = super::win::labels(n);
            assert_eq!(l.len(), n);
            for (i, a) in l.iter().enumerate() {
                for (j, b) in l.iter().enumerate() {
                    if i != j {
                        assert!(!b.starts_with(a.as_str()), "{a} is a prefix of {b}");
                    }
                }
            }
        }
    }
}
