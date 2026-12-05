use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::config::home;

pub type Lines = Vec<(i64, String)>;

pub fn parse(lrc: &str) -> Lines {
    let mut out = Vec::new();
    for raw in lrc.lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some(s) = rest.strip_prefix('[') {
            let Some(end) = s.find(']') else { break };
            let tag = &s[..end];
            rest = s[end + 1..].trim_start();
            let Some((m, sec)) = tag.split_once(':') else { continue };
            let (Ok(m), Ok(sec)) = (m.parse::<i64>(), sec.parse::<f64>()) else { continue };
            stamps.push(m * 60_000 + (sec * 1000.0).round() as i64);
        }
        for t in stamps {
            out.push((t, rest.to_owned()));
        }
    }
    out.sort_by_key(|l| l.0);
    out
}

pub fn at(lines: &Lines, ms: i64) -> Option<usize> {
    let i = lines.partition_point(|l| l.0 <= ms);
    i.checked_sub(1)
}

pub fn clean_title(t: &str) -> String {
    let mut s = t.to_owned();
    for (open, close) in [('(', ')'), ('[', ']')] {
        while let Some(a) = s.find(open) {
            let Some(b) = s[a..].find(close).map(|b| a + b) else { break };
            let inner = s[a + 1..b].to_lowercase();
            if ["official", "video", "lyric", "audio", "visualizer", "remaster", "4k", "hd", "mv"].iter().any(|w| inner.contains(w)) {
                s.replace_range(a..=b, "");
            } else {
                break;
            }
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn clean_artist(a: &str) -> String {
    let a = a.trim_end_matches(" - Topic").trim_end_matches("VEVO").trim();
    a.split(',').next().unwrap_or(a).trim().to_owned()
}

fn split_title(title: &str, artist: &str) -> (String, String) {
    let t = clean_title(title);
    let a = clean_artist(artist);
    if let Some((l, r)) = t.split_once(" - ")
        && (a.is_empty() || l.to_lowercase().contains(&a.to_lowercase()) || a.to_lowercase().contains(&l.trim().to_lowercase()))
    {
        return (r.trim().to_owned(), l.trim().to_owned());
    }
    (t, a)
}

fn cache_path(key: &str) -> PathBuf {
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    home().join(format!(".cache/loka/lyrics/{:016x}.lrc", h.finish()))
}

fn search(track: &str, artist: &str, len_s: f64) -> Option<String> {
    let mut args = vec!["-fsS".to_owned(), "--max-time".into(), "8".into(), "-A".into(), "loka-shell".into(), "--get".into()];
    args.push("--data-urlencode".into());
    args.push(format!("track_name={track}"));
    if !artist.is_empty() {
        args.push("--data-urlencode".into());
        args.push(format!("artist_name={artist}"));
    }
    args.push("https://lrclib.net/api/search".into());
    let out = Command::new("curl").args(&args).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let list = v.as_array()?;
    list.iter()
        .filter_map(|e| Some((e.get("syncedLyrics")?.as_str()?, e.get("duration").and_then(|d| d.as_f64()).unwrap_or(0.0))))
        .filter(|(s, d)| !s.is_empty() && (len_s <= 0.0 || (d - len_s).abs() < 6.0))
        .min_by(|a, b| (a.1 - len_s).abs().total_cmp(&(b.1 - len_s).abs()))
        .map(|(s, _)| s.to_owned())
}

pub fn fetch(title: &str, artist: &str, length_us: i64) -> Lines {
    let (track, art) = split_title(title, artist);
    if track.is_empty() {
        return Vec::new();
    }
    let path = cache_path(&format!("{track}|{art}"));
    if let Ok(s) = std::fs::read_to_string(&path) {
        return parse(&s);
    }
    let len_s = length_us as f64 / 1e6;
    let found = search(&track, &art, len_s).or_else(|| if art.is_empty() { None } else { search(&track, "", len_s) });
    let Some(text) = found else {
        if std::fs::create_dir_all(path.parent().unwrap_or(&path)).is_ok() {
            let _ = std::fs::write(&path, "");
        }
        return Vec::new();
    };
    if std::fs::create_dir_all(path.parent().unwrap_or(&path)).is_ok() {
        let _ = std::fs::write(&path, &text);
    }
    parse(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stamps_and_orders_them() {
        let l = parse("[00:12.50] two\n[00:01.00]one\n[01:02.00][01:30.25] chorus\n[ar: x]\n");
        assert_eq!(l, vec![(1000, "one".into()), (12500, "two".into()), (62000, "chorus".into()), (90250, "chorus".into())]);
        assert_eq!(at(&l, 500), None);
        assert_eq!(at(&l, 12500), Some(1));
        assert_eq!(at(&l, 99999), Some(3));
    }

    #[test]
    fn cleans_video_titles() {
        assert_eq!(clean_title("Kesariya (Official Video) [4K]"), "Kesariya");
        assert_eq!(clean_title("Song (feat. X)"), "Song (feat. X)");
        assert_eq!(split_title("Arijit Singh - Kesariya (Lyric Video)", "Arijit Singh VEVO"), ("Kesariya".into(), "Arijit Singh".into()));
        assert_eq!(split_title("Numb", "Linkin Park - Topic"), ("Numb".into(), "Linkin Park".into()));
    }
}
