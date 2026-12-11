use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;

const KEEP: usize = 200;
const SHOWN: usize = 40;
/// Larger copies are not kept: a screenshot fits, a pasted video does not.
pub const MAX_BYTES: u64 = 24 << 20;
static STORE: Mutex<()> = Mutex::new(());
static PRIVATE: std::sync::Once = std::sync::Once::new();

/// Apps whose copies are secrets: what they put on the clipboard is never written down.
const SECRET_APPS: [&str; 9] = ["keepassxc", "keepass", "bitwarden", "1password", "enpass", "proton pass", "seahorse", "secrets", "kwalletmanager"];

/// Password managers mark a secret with this target (KDE convention, used by KeePassXC).
fn secret_hint(targets: &str) -> bool {
    targets.lines().any(|t| t.trim() == "x-kde-passwordManagerHint")
}

fn secret_app(class: &str) -> bool {
    let c = class.to_lowercase();
    SECRET_APPS.iter().any(|a| c.contains(a))
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: u32,
    pub text: String,
    pub image: Option<PathBuf>,
    /// Pinned items stay on top and survive pruning and "clear".
    pub pinned: bool,
    pub kind: Kind,
}

/// What a text entry looks like, for its icon and how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Text,
    Link,
    /// A hex colour; the value is 0xRRGGBB.
    Colour(u32),
    Path,
    Code,
    Image,
}

pub fn kind_of(raw: &str) -> Kind {
    let t = raw.trim();
    if let Some(h) = t.strip_prefix('#')
        && matches!(h.len(), 3 | 6 | 8)
        && h.chars().all(|c| c.is_ascii_hexdigit())
    {
        let full: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h[..6].to_owned() };
        return Kind::Colour(u32::from_str_radix(&full, 16).unwrap_or(0));
    }
    if !t.contains(char::is_whitespace) && (t.starts_with("https://") || t.starts_with("http://")) {
        return Kind::Link;
    }
    if !t.contains('\n') && (t.starts_with('/') || t.starts_with("~/")) && !t.contains(' ') {
        return Kind::Path;
    }
    let marks = [";\n", "{\n", "fn ", "=> ", "def ", "import ", "#include", "const ", "let ", "</", "()"];
    if t.contains('\n') && marks.iter().filter(|m| t.contains(*m)).count() >= 2 {
        return Kind::Code;
    }
    Kind::Text
}

fn pins_path() -> PathBuf {
    dir().join("pins")
}

fn pins() -> Vec<u32> {
    std::fs::read_to_string(pins_path()).unwrap_or_default().split_whitespace().filter_map(|s| s.parse().ok()).collect()
}

fn save_pins(p: &[u32]) {
    let s: Vec<String> = p.iter().map(|i| i.to_string()).collect();
    let _ = write_private(&pins_path(), s.join("\n").as_bytes());
}

/// Write a file only the user can read (0600).
fn write_private(p: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(p)?.write_all(data)
}

/// The history folder, made 0700; the first time, older entries are made 0600 as well.
fn private_dir() -> PathBuf {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let d = dir();
    let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&d);
    PRIVATE.call_once(|| {
        let _ = std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700));
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let _ = std::fs::set_permissions(e.path(), std::fs::Permissions::from_mode(0o600));
        }
    });
    d
}

/// Pin or unpin an entry.
pub fn pin(id: u32) {
    let mut p = pins();
    if let Some(i) = p.iter().position(|x| *x == id) {
        p.remove(i);
    } else {
        p.push(id);
    }
    save_pins(&p);
}

fn dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"))
        .join("loka/clip")
}

fn entries() -> Vec<(u32, PathBuf)> {
    let mut v: Vec<(u32, PathBuf)> = std::fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            Some((p.file_stem()?.to_str()?.parse().ok()?, p))
        })
        .collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.0));
    v
}

fn ext(p: &std::path::Path) -> &str {
    p.extension().and_then(|e| e.to_str()).unwrap_or_default()
}

fn xclip(args: &[&str]) -> Vec<u8> {
    xclip_capped(args, MAX_BYTES).unwrap_or_default()
}

/// The clipboard in this form, or None when it is larger than `max` (xclip is stopped then).
fn xclip_capped(args: &[&str], max: u64) -> Option<Vec<u8>> {
    let mut c = Command::new("xclip").args(["-selection", "clipboard"]).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = Vec::new();
    let read = c.stdout.take().map(|s| s.take(max + 1).read_to_end(&mut out));
    let too_big = out.len() as u64 > max;
    if too_big {
        let _ = c.kill();
    }
    let _ = c.wait();
    (read.is_some_and(|r| r.is_ok()) && !too_big).then_some(out)
}

/// Which of the offered `targets` to keep, and the kind it is stored as (txt, png, jpeg, webp);
/// None for secrets (marked so, or copied from a password manager, `class`) and other data.
pub fn choose<'a>(targets: &[&'a str], class: &str) -> Option<(&'a str, &'static str)> {
    if targets.contains(&"x-kde-passwordManagerHint") || secret_app(class) {
        return None;
    }
    for (t, kind) in [("image/png", "png"), ("image/jpeg", "jpeg"), ("image/webp", "webp")] {
        if let Some(t) = targets.iter().find(|x| **x == t) {
            return Some((t, kind));
        }
    }
    let text = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "STRING"];
    text.iter()
        .find_map(|p| targets.iter().find(|x| *x == p))
        .or_else(|| targets.iter().find(|t| t.starts_with("text/plain")))
        .map(|t| (*t, "txt"))
}

/// Keep what was just copied. `class` is the focused window's class, to leave password managers out.
pub fn store(class: &str) {
    let _lock = STORE.lock();
    let targets = String::from_utf8_lossy(&xclip(&["-t", "TARGETS", "-o"])).into_owned();
    if secret_hint(&targets) || secret_app(class) {
        return;
    }
    let (data, kind) = if let Some(t) = targets.lines().find(|t| matches!(*t, "image/png" | "image/jpeg" | "image/webp")) {
        (xclip(&["-t", t, "-o"]), &t[6..])
    } else if targets.lines().any(|t| matches!(t, "UTF8_STRING" | "STRING") || t.starts_with("text/plain")) {
        (xclip(&["-o"]), "txt")
    } else {
        return;
    };
    keep_locked(&data, kind);
}

/// Keep `data` read from the clipboard (Wayland: read through data-control in wl.rs).
pub fn keep(data: &[u8], kind: &str) {
    let _lock = STORE.lock();
    keep_locked(data, kind);
}

fn keep_locked(data: &[u8], kind: &str) {
    if data.is_empty() {
        return;
    }
    let d = private_dir();
    let old = entries();
    for (_, p) in &old {
        if ext(p) == kind && std::fs::read(p).is_ok_and(|b| b == data) {
            let _ = std::fs::remove_file(p);
        }
    }
    let id = old.first().map_or(0, |e| e.0) + 1;
    let _ = write_private(&d.join(format!("{id}.{kind}")), data);
    let pinned = pins();
    for (_, p) in entries().into_iter().filter(|e| !pinned.contains(&e.0)).skip(KEEP) {
        let _ = std::fs::remove_file(p);
    }
}

fn describe(p: &std::path::Path) -> String {
    let kib = std::fs::metadata(p).map_or(0, |m| m.len() / 1024);
    let dims = std::fs::File::open(p).ok().and_then(|f| png::Decoder::new(std::io::BufReader::new(f)).read_info().ok()).map(|r| {
        let i = r.info();
        format!("{}x{}", i.width, i.height)
    });
    format!("{} · {kib} KiB", dims.unwrap_or_else(|| ext(p).to_owned()))
}

pub fn list() -> Vec<Item> {
    let pinned = pins();
    let mut all = entries();
    // pinned first, each group newest first
    all.sort_by_key(|e| (!pinned.contains(&e.0), std::cmp::Reverse(e.0)));
    all.into_iter()
        .take(SHOWN)
        .map(|(id, p)| {
            let pinned = pinned.contains(&id);
            if ext(&p) != "txt" {
                return Item { id, text: describe(&p), image: Some(p), pinned, kind: Kind::Image };
            }
            let mut head = Vec::with_capacity(300);
            let _ = std::fs::File::open(&p).map(|f| f.take(300).read_to_end(&mut head));
            let raw = String::from_utf8_lossy(&head).trim_end_matches('\u{fffd}').to_string();
            let kind = kind_of(&raw);
            let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
            Item { id, text, image: None, pinned, kind }
        })
        .collect()
}

/// An entry as the types to offer it as, and its bytes (Wayland: loka serves the clipboard).
pub fn payload(id: u32) -> Option<(Vec<&'static str>, Vec<u8>)> {
    let (_, p) = entries().into_iter().find(|e| e.0 == id)?;
    let mimes = match ext(&p) {
        "txt" => vec!["text/plain;charset=utf-8", "text/plain", "UTF8_STRING", "STRING", "TEXT"],
        "png" => vec!["image/png"],
        "jpeg" => vec!["image/jpeg"],
        "webp" => vec!["image/webp"],
        _ => return None,
    };
    Some((mimes, std::fs::read(&p).ok()?))
}

pub fn copy(id: u32) {
    let Some((_, p)) = entries().into_iter().find(|e| e.0 == id) else { return };
    let target = if ext(&p) == "txt" { "UTF8_STRING".to_owned() } else { format!("image/{}", ext(&p)) };
    let _ = Command::new("xclip")
        .args(["-selection", "clipboard", "-t", &target, "-i"])
        .arg(&p)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn delete(id: u32) {
    for (_, p) in entries().into_iter().filter(|e| e.0 == id) {
        let _ = std::fs::remove_file(p);
    }
    let mut p = pins();
    p.retain(|x| *x != id);
    save_pins(&p);
}

/// Clear the history; pinned entries stay.
pub fn wipe() {
    let pinned = pins();
    for (_, p) in entries().into_iter().filter(|e| !pinned.contains(&e.0)) {
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_left_out() {
        assert!(secret_hint("TARGETS\nUTF8_STRING\nx-kde-passwordManagerHint\n"));
        assert!(!secret_hint("TARGETS\nUTF8_STRING\ntext/plain\n"));
        assert!(secret_app("KeePassXC"));
        assert!(secret_app("Bitwarden"));
        assert!(!secret_app("com.mitchellh.ghostty"));
    }

    #[test]
    fn wayland_targets() {
        let t = ["text/plain", "text/plain;charset=utf-8", "UTF8_STRING"];
        assert_eq!(choose(&t, "foot"), Some(("text/plain;charset=utf-8", "txt")));
        assert_eq!(choose(&["image/png", "text/uri-list"], "firefox"), Some(("image/png", "png")));
        assert_eq!(choose(&["text/plain", "x-kde-passwordManagerHint"], "x"), None);
        assert_eq!(choose(&["text/plain"], "org.keepassxc.KeePassXC"), None);
        assert_eq!(choose(&["application/x-thing"], "x"), None);
    }

    #[test]
    fn kinds() {
        assert_eq!(kind_of("#ff8800"), Kind::Colour(0xff8800));
        assert_eq!(kind_of(" #f80 "), Kind::Colour(0xff8800));
        assert_eq!(kind_of("https://example.org/a?b=1"), Kind::Link);
        assert_eq!(kind_of("see https://x.org"), Kind::Text);
        assert_eq!(kind_of("~/dotfiles/loka"), Kind::Path);
        assert_eq!(kind_of("fn main() {\n    let x = 1;\n}"), Kind::Code);
        assert_eq!(kind_of("hello world"), Kind::Text);
    }
}
