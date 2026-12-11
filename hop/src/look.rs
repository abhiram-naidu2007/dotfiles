//! How hop draws: colours from the desktop palette, shapes from the current world.

use std::collections::HashMap;
use std::path::PathBuf;

use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub f32, pub f32, pub f32, pub f32);

impl Rgba {
    pub fn hex(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        if s.len() != 6 {
            return None;
        }
        let v = u32::from_str_radix(s, 16).ok()?;
        let c = |sh: u32| ((v >> sh) & 0xff) as f32 / 255.0;
        Some(Rgba(c(16), c(8), c(0), 1.0))
    }

    pub fn alpha(self, a: f32) -> Self {
        Rgba(self.0, self.1, self.2, a)
    }

    fn paint(self) -> Paint<'static> {
        let mut p = Paint::default();
        p.set_color_rgba8((self.0 * 255.0) as u8, (self.1 * 255.0) as u8, (self.2 * 255.0) as u8, (self.3 * 255.0) as u8);
        p.anti_alias = true;
        p
    }
}

pub struct Look {
    pub bg: Rgba,
    pub fg: Rgba,
    pub dim: Rgba,
    pub edge: Rgba,
    pub edge_w: f32,
    pub radius: f32,
    /// a solid copy of the chip drawn behind it, moved by (dx, dy): the comic-book offset of Verse
    pub shadow: Option<(Rgba, f32, f32)>,
    pub bar: Option<Rgba>,
    label: FontVec,
    caption: FontVec,
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

fn palette() -> HashMap<String, String> {
    let p = home().join(".cache/theme/palette.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str::<HashMap<String, serde_json::Value>>(&s).ok())
        .map(|m| m.into_iter().filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_owned()))).collect())
        .unwrap_or_default()
}

fn font(candidates: &[&str]) -> FontVec {
    let fonts = home().join(".local/share/fonts");
    for c in candidates {
        let p = if c.starts_with('/') { PathBuf::from(c) } else { fonts.join(c) };
        if let Ok(bytes) = std::fs::read(&p)
            && let Ok(f) = FontVec::try_from_vec(bytes) {
                return f;
            }
    }
    // last resort: any DejaVu, present on every Ubuntu
    let b = std::fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf").expect("hop: no usable font");
    FontVec::try_from_vec(b).expect("hop: bad font")
}

impl Look {
    pub fn load() -> Self {
        let p = palette();
        let c = |k: &str, fb: &str| p.get(k).and_then(|v| Rgba::hex(v)).or_else(|| Rgba::hex(fb)).unwrap();
        let world = std::env::var("HOP_WORLD")
            .ok()
            .unwrap_or_else(|| std::fs::read_to_string(home().join(".local/state/rice/world")).unwrap_or_default())
            .trim()
            .to_owned();
        let paper = p.get("mode").map(String::as_str) == Some("paper");
        let bold = ["JetBrainsMonoNLNerdFontMono-Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"];
        let heavy = ["JetBrainsMonoNLNerdFontMono-ExtraBold.ttf", "JetBrainsMonoNLNerdFontMono-Bold.ttf"];
        let inter = ["/usr/share/fonts/opentype/inter/Inter-SemiBold.otf", "JetBrainsMonoNLNerdFontMono-Medium.ttf"];
        let mut l = Look {
            bg: c("surface", "#202020"),
            fg: c("fg", "#e8e8e8"),
            dim: c("dim", "#888888"),
            edge: c("accent", "#bebebe"),
            edge_w: 1.5,
            radius: 8.0,
            shadow: None,
            bar: None,
            label: font(&bold),
            caption: font(&inter),
        };
        match world.as_str() {
            // ink: a white card, black letters, square corners
            "sumi" => {
                l.bg = c("fg", "#f2f2f2");
                l.fg = c("crust", "#000000");
                l.dim = c("surface2", "#555555");
                l.edge = c("crust", "#000000");
                l.edge_w = 2.0;
                l.radius = 0.0;
            }
            "meridian" => l.radius = 3.0,
            "sakuga" => l.radius = 2.0,
            "katha" => l.radius = 10.0,
            "toon" => {
                l.radius = 12.0;
                l.edge_w = 2.0;
            }
            // Fluent: a quiet layer, a hairline edge and the accent as a short bar under the letters
            "fluent" => {
                l.bg = c("surface", "#2b2b2b");
                l.edge = c("fg", "#ffffff").alpha(0.14);
                l.edge_w = 1.0;
                l.radius = 6.0;
                l.bar = Some(c("accent", "#60cdff"));
                l.caption = font(&inter);
            }
            // Spider-Verse: a yellow caption box, ink outline, cyan misprint behind it
            "verse" => {
                l.bg = c("bryellow", "#ffe14d");
                l.fg = c("crust", "#0b0618");
                l.dim = c("crust", "#0b0618").alpha(0.45);
                l.edge = c("crust", "#0b0618");
                l.edge_w = 2.5;
                l.radius = 0.0;
                l.shadow = Some((c("accent2", "#2de2e6"), 4.0, 4.0));
                l.label = font(&heavy);
            }
            _ => {}
        }
        if paper && world != "sumi" {
            l.shadow = l.shadow.map(|(_, dx, dy)| (c("dim", "#777777"), dx, dy));
        }
        l
    }

    pub fn text_w(&self, s: &str, size: f32, caption: bool) -> f32 {
        let f = if caption { &self.caption } else { &self.label };
        let sf = f.as_scaled(PxScale::from(size));
        s.chars().map(|ch| sf.h_advance(f.glyph_id(ch))).sum()
    }
}

pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    if r <= 0.01 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

pub fn fill(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgba) {
    if let Some(p) = rounded(x, y, w, h, r) {
        pm.fill_path(&p, &c.paint(), FillRule::Winding, Transform::identity(), None);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn stroke(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, c: Rgba) {
    let half = width / 2.0;
    if let Some(p) = rounded(x + half, y + half, w - width, h - width, (r - half).max(0.0)) {
        let s = Stroke { width, ..Stroke::default() };
        pm.stroke_path(&p, &c.paint(), &s, Transform::identity(), None);
    }
}

/// Draw `s` with its left edge at x and its baseline at y. Returns the advance.
#[allow(clippy::too_many_arguments)]
pub fn text(pm: &mut Pixmap, look: &Look, s: &str, x: f32, y: f32, size: f32, c: Rgba, caption: bool) -> f32 {
    let f = if caption { &look.caption } else { &look.label };
    let scale = PxScale::from(size);
    let sf = f.as_scaled(scale);
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let mut pen = x;
    let data = pm.data_mut();
    for ch in s.chars() {
        let id = f.glyph_id(ch);
        let g = id.with_scale_and_position(scale, point(pen, y));
        if let Some(og) = f.outline_glyph(g) {
            let b = og.px_bounds();
            og.draw(|gx, gy, cov| {
                let px = b.min.x as i32 + gx as i32;
                let py = b.min.y as i32 + gy as i32;
                if px < 0 || py < 0 || px >= w || py >= h {
                    return;
                }
                let a = (cov * c.3).clamp(0.0, 1.0);
                let i = ((py * w + px) * 4) as usize;
                // premultiplied source-over
                for (k, v) in [c.0, c.1, c.2].into_iter().enumerate() {
                    let d = data[i + k] as f32 / 255.0;
                    data[i + k] = ((v * a + d * (1.0 - a)) * 255.0).round() as u8;
                }
                let da = data[i + 3] as f32 / 255.0;
                data[i + 3] = ((a + da * (1.0 - a)) * 255.0).round() as u8;
            });
        }
        pen += sf.h_advance(id);
    }
    pen - x
}

pub fn ascent(look: &Look, size: f32, caption: bool) -> f32 {
    let f = if caption { &look.caption } else { &look.label };
    f.as_scaled(PxScale::from(size)).ascent()
}
