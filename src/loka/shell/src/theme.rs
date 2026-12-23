use std::collections::HashMap;
use std::path::PathBuf;

use crate::anim::Ease;
use crate::canvas::Rgba;
use crate::config::home;

/// The worlds' colours and old names: src/theme/worlds.json, the one file apply.py, rice and
/// Settings read too. Built in, so loka needs no file at run time.
fn worlds() -> &'static serde_json::Value {
    static W: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    W.get_or_init(|| serde_json::from_str(include_str!("../../../theme/worlds.json")).unwrap_or_default())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldId {
    /// Braun obsidian charcoal, crisp 1px edges, one surgical red signal. The default.
    Signal,
    /// Pure OLED black, razor-sharp 0px edges, Nothing red for errors only.
    Noir,
    /// Wallpaper-derived hues inside the same Swiss 1px / 4px grid.
    Prism,
}

impl WorldId {
    pub const ALL: [WorldId; 3] = [
        WorldId::Signal,
        WorldId::Noir,
        WorldId::Prism,
    ];

    pub fn parse(name: &str) -> Self {
        let name = name.trim();
        let found = |n: &str| Self::ALL.into_iter().find(|w| w.name() == n);
        found(name)
            .or_else(|| {
                let w = worlds().as_object()?;
                w.iter()
                    .find(|(_, v)| v["old"].as_array().is_some_and(|o| o.iter().any(|x| x == name)))
                    .and_then(|(k, _)| found(k))
            })
            .unwrap_or(WorldId::Signal)
    }

    pub fn name(self) -> &'static str {
        match self {
            WorldId::Signal => "signal",
            WorldId::Noir => "noir",
            WorldId::Prism => "prism",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            WorldId::Signal => "Signal",
            WorldId::Noir => "Noir",
            WorldId::Prism => "Prism",
        }
    }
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
    pub dur_ms: u32,
    pub ease: Ease,
    pub labels: [&'static str; 3],
}

impl World {
    /// Unified Swiss / Braun design system: Inter + JetBrainsMono Nerd Font only,
    /// crisp 1px borders, 0px (Noir) or 9px (Signal/Prism) corners.
    pub fn get(id: WorldId) -> Self {
        let sharp = id == WorldId::Noir;
        World {
            id,
            display: "Inter",
            text: "JetBrainsMono Nerd Font",
            text_weight: 600,
            tracking: 0.6,
            pill_h: 24.0,
            radius: if sharp { 0.0 } else { 9.0 },
            border: 1.0,
            dur_ms: 160,
            ease: Ease::OutQuint,
            labels: ["CPU", "RAM", "GPU"],
        }
    }

    pub fn labels_are_glyphs(&self) -> bool {
        false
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
    pub square: bool,
}

impl Island {
    pub fn round(&self, r: f32) -> f32 {
        if self.square { 0.0 } else { r.min(12.0) }
    }

    pub fn mix(self, o: Self, t: f32) -> Self {
        Self {
            bg: self.bg.mix(o.bg, t),
            fg: self.fg.mix(o.fg, t),
            on: self.on.mix(o.on, t),
            crit: self.crit.mix(o.crit, t),
            muted: self.muted.mix(o.muted, t),
            line: self.line.mix(o.line, t),
            hover: self.hover.mix(o.hover, t),
            square: o.square,
        }
    }

    pub fn from(t: &Theme) -> Self {
        let own = &worlds()[t.world.id.name()]["island"];
        let h = |k: &str| own[k].as_str().and_then(Rgba::hex).unwrap_or(Rgba::new(1.0, 1.0, 1.0, 1.0));
        let (mut bg, mut fg, mut on, mut crit) = (h("bg"), h("fg"), h("on"), h("crit"));
        let p = &t.pal;
        let mut muted = fg.alpha(0.62);
        if p.raw("accent").is_some() {
            muted = p.c("dim", "#858585");
            if p.raw("mode") == Some("paper") {
                bg = p.c("bg", "#ebe6dc");
                fg = p.c("fg", "#1e1e1e");
                on = fg;
                crit = p.c("crit", "#b5302a");
            } else {
                bg = p.c("crust", "#0c0c0c");
                fg = p.c("fg", "#e4e4e4");
                on = p.c("accent", "#e4e4e4");
                crit = p.c("crit", "#ff453a");
            }
        }
        let square = p.raw("radius").map_or(t.world.radius == 0.0, |r| r == "0");
        Island { bg, fg, on, crit, muted, line: fg.alpha(0.22), hover: fg.alpha(0.10), square }
    }

    pub fn fg_on(&self, c: Rgba) -> Rgba {
        let lc = c.luma();
        let ratio = |o: Rgba| {
            let (hi, lo) = if o.luma() > lc { (o.luma(), lc) } else { (lc, o.luma()) };
            (hi + 0.05) / (lo + 0.05)
        };
        let white = Rgba::new(1.0, 1.0, 1.0, 1.0);
        if ratio(self.bg) >= ratio(white) { self.bg } else { white }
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
        assert_eq!(w.keys().map(String::as_str).collect::<Vec<_>>(), names);
        for (k, v) in w {
            for c in ["bg", "fg", "on", "crit"] {
                assert!(v["island"][c].as_str().and_then(Rgba::hex).is_some(), "{k}: island.{c}");
            }
        }
    }

    #[test]
    fn old_names_still_parse() {
        assert_eq!(WorldId::parse("meridian"), WorldId::Signal);
        assert_eq!(WorldId::parse("verse"), WorldId::Prism);
        assert_eq!(WorldId::parse(" noir\n"), WorldId::Noir);
        assert_eq!(WorldId::parse("unknown"), WorldId::Signal);
    }
}
