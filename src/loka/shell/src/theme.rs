use std::collections::HashMap;
use std::path::PathBuf;

use crate::anim::Ease;
use crate::canvas::Rgba;
use crate::config::home;

/// The worlds' colours and old names: src/theme/worlds.json, the one file the theme writer
/// (apply.py), rice and Settings read too. Built in, so loka needs no file at run time.
fn worlds() -> &'static serde_json::Value {
    static W: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    W.get_or_init(|| serde_json::from_str(include_str!("../../../theme/worlds.json")).unwrap_or_default())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldId {
    /// Graphite and one red signal: near-monochrome, mono type, quick and exact. The default.
    Signal,
    /// Deep indigo, gold and rose: lacquered pills, Telugu letterforms, a slow sway.
    Velvet,
    /// The wallpaper's own colours (lightness and contrast stay fixed): slanted, bold, italic.
    Prism,
    /// Ink: pure black and white, one seal-red accent, sharp corners.
    Noir,
}

impl WorldId {
    pub const ALL: [WorldId; 4] = [WorldId::Signal, WorldId::Velvet, WorldId::Prism, WorldId::Noir];

    /// A world by its name. The names before December 2026 still work: the three worlds that
    /// were dropped (toon, fluent, verse) take their colours from the wallpaper now, as Prism.
    /// A world by name, or by a name it had before (worlds.json lists them); Signal otherwise.
    pub fn parse(name: &str) -> Self {
        let name = name.trim();
        let found = |n: &str| Self::ALL.into_iter().find(|w| w.name() == n);
        found(name)
            .or_else(|| {
                let w = worlds().as_object()?;
                w.iter().find(|(_, v)| v["old"].as_array().is_some_and(|o| o.iter().any(|x| x == name))).and_then(|(k, _)| found(k))
            })
            .unwrap_or(WorldId::Signal)
    }

    /// The folder and file name: ~/dotfiles/assets/wallpaper/NAME, ~/.cache/rice/world.
    pub fn name(self) -> &'static str {
        match self {
            WorldId::Signal => "signal",
            WorldId::Velvet => "velvet",
            WorldId::Prism => "prism",
            WorldId::Noir => "noir",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            WorldId::Signal => "Signal",
            WorldId::Velvet => "Velvet",
            WorldId::Prism => "Prism",
            WorldId::Noir => "Noir",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WsStyle {
    Dash,
    Akshara,
    Slash,
}

#[derive(Clone, Debug)]
pub struct World {
    pub id: WorldId,
    pub display: &'static str,
    pub text: &'static str,
    pub text_weight: u16,
    pub tracking: f32,
    pub pill_h: f32,
    pub radius: f32,
    pub border: f32,
    pub skew: f32,
    pub lacquer: bool,
    pub dur_ms: u32,
    pub ease: Ease,
    pub labels: [&'static str; 3],
    pub workspace: WsStyle,
}

impl World {
    pub fn get(id: WorldId) -> Self {
        let (g, v, p, n) = (id == WorldId::Signal, id == WorldId::Velvet, id == WorldId::Prism, id == WorldId::Noir);
        World {
            id,
            display: if g {
                "Paper Mono"
            } else if v {
                "Ramaraja"
            } else {
                "Inter Tight"
            },
            text: if g {
                "Paper Mono"
            } else if v {
                "Anek Telugu"
            } else {
                "Inter Tight"
            },
            text_weight: if g { 500 } else if p || n { 700 } else { 600 },
            tracking: if g { 1.4 } else if p { 0.4 } else if n { 1.0 } else { 0.0 },
            // one height for every world, so the bar (and the space niri keeps for it) never changes
            // the 22 pt working height of a Mac's menu bar items (24 px here, see bar.rs pt)
            pill_h: 24.0,
            radius: if g { 3.0 } else if p { 2.0 } else if n { 0.0 } else { 11.0 },
            border: if p { 0.0 } else if n { 2.0 } else { 1.0 },
            skew: if p { -0.28 } else { 0.0 },
            lacquer: v,
            // Signal, Prism and Noir slow into place and never pass it; Velvet sways
            dur_ms: if g { 180 } else if v { 360 } else { 220 },
            ease: if v { Ease::InOutSine } else { Ease::OutQuint },
            labels: if g {
                ["SYS", "MEM", "GPU"]
            } else if v {
                ["\u{f035b}", "\u{f061a}", "\u{f08ae}"]
            } else {
                ["CPU", "RAM", "GPU"]
            },
            workspace: if v {
                WsStyle::Akshara
            } else if p {
                WsStyle::Slash
            } else {
                WsStyle::Dash
            },
        }
    }

    pub fn labels_are_glyphs(&self) -> bool {
        self.id == WorldId::Velvet
    }
}

#[derive(Clone, Debug)]
pub struct Palette {
    map: HashMap<String, String>,
}

impl Palette {
    pub fn raw(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    pub fn c(&self, key: &str, fallback: &str) -> Rgba {
        self.map
            .get(key)
            .and_then(|v| Rgba::hex(v))
            .or_else(|| Rgba::hex(fallback))
            .unwrap_or(Rgba::new(1.0, 1.0, 1.0, 1.0))
    }
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub world: World,
    pub pal: Palette,
}

pub fn palette_path() -> PathBuf {
    home().join(".cache/theme/palette.json")
}

pub fn world_path() -> PathBuf {
    home().join(".local/state/rice/world")
}

impl Theme {
    pub fn load() -> Self {
        let map = std::fs::read_to_string(palette_path())
            .ok()
            .and_then(|s| serde_json::from_str::<HashMap<String, serde_json::Value>>(&s).ok())
            .map(|m| m.into_iter().filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_owned()))).collect())
            .unwrap_or_default();
        let name = std::env::var("LOKA_WORLD").ok().unwrap_or_else(|| std::fs::read_to_string(world_path()).unwrap_or_default());
        Theme { world: World::get(WorldId::parse(&name)), pal: Palette { map } }
    }
}

pub fn rice_look(pal: &Palette) -> (String, String) {
    let st = home().join(".local/state/rice");
    let r = |f: &str| std::fs::read_to_string(st.join(f)).map(|s| s.trim().to_owned()).unwrap_or_default();
    let scene = r("scene");
    let mood = pal.raw("mode").unwrap_or("night").to_owned();
    (if scene.is_empty() { "picture".into() } else { scene }, mood)
}

#[derive(Clone, Copy, Debug)]
pub struct Island {
    pub bg: Rgba,
    pub fg: Rgba,
    pub on: Rgba,
    pub crit: Rgba,
    pub muted: Rgba,
    pub line: Rgba,
    pub hover: Rgba,
}

impl Island {
    /// Blend towards `o` by `t`, for the colour cross-fade when the world or mood changes.
    pub fn mix(self, o: Self, t: f32) -> Self {
        Self {
            bg: self.bg.mix(o.bg, t),
            fg: self.fg.mix(o.fg, t),
            on: self.on.mix(o.on, t),
            crit: self.crit.mix(o.crit, t),
            muted: self.muted.mix(o.muted, t),
            line: self.line.mix(o.line, t),
            hover: self.hover.mix(o.hover, t),
        }
    }

    pub fn from(t: &Theme) -> Self {
        let own = &worlds()[t.world.id.name()]["island"];
        let h = |k: &str| own[k].as_str().and_then(Rgba::hex).unwrap_or(Rgba::new(1.0, 1.0, 1.0, 1.0));
        let (mut bg, mut fg, mut on, mut crit) = (h("bg"), h("fg"), h("on"), h("crit"));
        let p = &t.pal;
        if p.raw("accent").is_some() {
            if p.raw("mode") == Some("paper") {
                bg = p.c("bg", "#e4e2dd");
                fg = p.c("fg", "#222222");
                on = fg;
                crit = p.c("red", "#aa3333");
            } else if t.world.id == WorldId::Prism {
                bg = p.c("crust", "#0a0b10");
                fg = p.c("fg", "#f4f6fa");
                on = p.c("accent", "#e23a42");
                crit = p.c("red", "#ff4d57");
            }
        }
        Island { bg, fg, on, crit, muted: fg.alpha(0.45), line: fg.alpha(0.10), hover: fg.alpha(0.10) }
    }

    pub fn fg_on(&self, c: Rgba) -> Rgba {
        if c.luma() > 0.6 { self.bg } else { Rgba::new(1.0, 1.0, 1.0, 1.0) }
    }
}

#[cfg(test)]
mod world_file {
    use super::*;

    #[test]
    fn worlds_json_matches_the_worlds() {
        let w = worlds().as_object().expect("worlds.json is an object");
        let mut names: Vec<&str> = WorldId::ALL.iter().map(|w| w.name()).collect();
        names.sort_unstable();
        assert_eq!(w.keys().map(String::as_str).collect::<Vec<_>>(), names);   // serde_json keeps keys sorted
        for (k, v) in w {
            for c in ["bg", "fg", "on", "crit"] {
                assert!(v["island"][c].as_str().and_then(Rgba::hex).is_some(), "{k}: island.{c}");
            }
        }
    }

    #[test]
    fn old_names_still_parse() {
        assert_eq!(WorldId::parse("katha"), WorldId::Velvet);
        assert_eq!(WorldId::parse("verse"), WorldId::Prism);
        assert_eq!(WorldId::parse(" noir\n"), WorldId::Noir);
        assert_eq!(WorldId::parse("unknown"), WorldId::Signal);
    }
}
