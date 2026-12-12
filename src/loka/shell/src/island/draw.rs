//! Drawing the island: its shape, the collapsed pill and the open panel.
use super::*;

impl Island {
    pub(super) fn panel_rect(&self, now: Instant) -> (f32, f32, f32) {
        let w = self.w.value(now);
        let h = self.h.value(now);
        ((SURF_W as f32 - w) / 2.0, w, h)
    }

    pub fn input_rects(&self, now: Instant) -> Vec<IRect> {
        let (x, w, h) = self.panel_rect(now);
        if self.expanded {
            vec![IRect::new(0, 0, SURF_W as i32, SURF_H as i32)]
        } else if self.stowed() {
            let hw = w.max(HOT_W);
            vec![IRect::new(((SURF_W as f32 - hw) / 2.0) as i32, 0, hw.ceil() as i32, 1)]
        } else {
            vec![IRect::new(x as i32, 0, w.ceil() as i32, h.ceil() as i32)]
        }
    }

    pub(super) fn draw_shape(&self, pm: &mut Pixmap, x: f32, w: f32, h: f32, full_h: f32) {
        let r = if self.expanded || full_h > PILL_H + 4.0 { 26.0f32.min(h / 2.0) } else { (h / 2.0).min(18.0) };
        let mut pb = PathBuilder::new();
        pb.move_to(x - FLARE, 0.0);
        pb.quad_to(x, 0.0, x, FLARE.min(h));
        pb.line_to(x, h - r);
        pb.cubic_to(x, h - r * 0.45, x + r * 0.45, h, x + r, h);
        pb.line_to(x + w - r, h);
        pb.cubic_to(x + w - r * 0.45, h, x + w, h - r * 0.45, x + w, h - r);
        pb.line_to(x + w, FLARE.min(h));
        pb.quad_to(x + w, 0.0, x + w + FLARE, 0.0);
        pb.close();
        if let Some(p) = pb.finish() {
            pm.fill_path(&p, &canvas::paint(self.pal.bg), FillRule::Winding, Transform::identity(), None);
        }
    }

    pub(super) fn render_content(&mut self, fonts: &mut Fonts, m: &Model, now: Instant) {
        let (cw, ch) = (self.content.width() as i32, self.content.height() as i32);
        canvas::clear(&mut self.content, IRect::new(0, 0, cw, ch));
        let mut ui = Ui {
            pm: &mut self.content,
            fonts,
            th: self.pal,
            font: "OpenMono",
            size: 15.0,
            x: PAD,
            w: PANEL_W - PAD * 2.0,
            y: 0.0,
            hits: Vec::new(),
            hover: self.hover,
            alpha: 1.0,
            hover_k: self.hover_k.value(now),
            prev: self.prev_hover,
            prev_k: self.prev_k.value(now),
            k: 0.0,
            press: self.press_key,
            press_k: self.press_t.value(now),
        };
        crate::pages::draw(self.page, &mut ui, m, now);
        self.content_h = ui.y;
        self.hits = ui.hits;
        self.content_dirty = false;
    }

    pub(super) fn pal_at(&self, now: Instant) -> Pal {
        if self.pal_t.running(now) { self.pal_from.mix(self.pal, self.pal_t.value(now)) } else { self.pal }
    }

    pub fn render(&mut self, pm: &mut Pixmap, fonts: &mut Fonts, m: &Model, now: Instant) -> IRect {
        // during a colour cross-fade, draw with the blended palette, then put the target back
        let fading = self.pal_t.running(now);
        if fading {
            self.content_dirty = true;
        }
        if !self.swap.running(now) {
            self.old = None;
        }
        let target = self.pal;
        self.pal = self.pal_at(now);
        let r = self.render_inner(pm, fonts, m, now);
        self.pal = target;
        if fading {
            // the next frame redraws the content with the next blend
            self.content_dirty = true;
        }
        r
    }

    pub(super) fn render_inner(&mut self, pm: &mut Pixmap, fonts: &mut Fonts, m: &Model, now: Instant) -> IRect {
        if self.hovering(now) {
            self.content_dirty = true;
        }
        if self.content_dirty && self.expanded {
            let before = self.content_h;
            let t0 = Instant::now();
            self.render_content(fonts, m, now);
            self.last_content_ms = t0.elapsed().as_secs_f32() * 1000.0;
            // shorter content (a search, a page change) must not leave the view past its end
            let view = SURF_H as f32 - 2.0 - PAD * 2.0;
            let max = (self.content_h - view).max(0.0);
            if self.scroll.target() > max {
                self.scroll.snap(max);
            }
            if (before - self.content_h).abs() > 0.5 {
                self.retarget(now);
            }
        }
        let (x, w, full_h) = self.panel_rect(now);
        let lift = self.stow.value(now).clamp(0.0, 1.0) * (full_h + 2.0);
        let h = (full_h - lift).max(0.0);
        let bx = IRect::new((x - FLARE - 2.0).floor() as i32, 0, (w + FLARE * 2.0 + 4.0).ceil() as i32, (h + 2.0).ceil() as i32);
        let l = self.last_box;
        let x0 = bx.x.min(l.x);
        let x1 = (bx.x + bx.w).max(l.x + l.w);
        let full = IRect::new(x0, 0, x1 - x0, bx.h.max(l.h)).clip(pm.width() as i32, pm.height() as i32);
        self.last_box = bx;
        canvas::clear(pm, full);
        if h > 0.5 {
            self.draw_shape(pm, x, w, h, full_h);
        }
        let fade = self.fade.value(now);
        if fade > 0.01 && (self.expanded || self.fade.running(now)) {
            let vis = (h - PAD).max(0.0) as u32;
            if vis > 0 {
                let sy = self.scroll.value(now).round() as i32;
                let rows = vis.min((self.content_h.ceil() as i32 + 2 - sy).max(0) as u32);
                let ox = (x + (w - PANEL_W) / 2.0) as i32;
                let s = self.swap.value(now).clamp(0.0, 1.0);
                if let Some((old, oh)) = &self.old {
                    let orows = vis.min(oh.ceil() as u32 + 2);
                    canvas::blit_clip(pm, old, ox, PAD as i32, orows, fade * (1.0 - s), (x + 8.0) as i32, (x + w - 8.0) as i32);
                }
                let k = if self.old.is_some() { s } else { 1.0 };
                canvas::blit_clip_from(pm, &self.content, ox, PAD as i32, sy, rows, fade * k, (x + 8.0) as i32, (x + w - 8.0) as i32);
                let view = vis as f32;
                if self.content_h > view + 1.0 {
                    // thin scrollbar on the right edge
                    let th = (view * view / self.content_h).max(24.0);
                    let ty = PAD + (view - th) * (sy as f32 / (self.content_h - view)).clamp(0.0, 1.0);
                    canvas::fill_round(pm, x + w - 7.0, ty, 3.0, th, 1.5, self.pal.fg.alpha(0.25 * fade), Transform::identity());
                }
                if let Some(k) = self.focus
                    && let Some(hit) = self.hits.iter().find(|h| h.key == k)
                {
                    let r = hit.rect;
                    let (fx, fy) = (ox as f32 + r.x as f32 - 3.0, PAD + r.y as f32 - 3.0 - self.scroll.value(now));
                    if fy + r.h as f32 + 6.0 < h {
                        canvas::stroke_round(pm, fx, fy, r.w as f32 + 6.0, r.h as f32 + 6.0, 13.0, 2.0, self.pal.on.alpha(fade), Transform::identity());
                    }
                }
            }
        }
        if !self.expanded && fade < 0.5 && h > 0.5 {
            self.draw_collapsed(pm, fonts, x, w, full_h, -lift, now);
        }
        self.dirty = false;
        full
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_collapsed(&self, pm: &mut Pixmap, fonts: &mut Fonts, x: f32, w: f32, h: f32, oy: f32, now: Instant) {
        let p = self.pal;
        let cy = oy + h / 2.0;
        if let Some((kind, v, muted, _)) = self.osd {
            let g = match kind {
                "bright" => "\u{f00df}",
                "mic" => if muted { "\u{f036d}" } else { "\u{f036c}" },
                _ => if muted { "\u{f075f}" } else if v > 0.66 { "\u{f057e}" } else if v > 0.33 { "\u{f0580}" } else { "\u{f057f}" },
            };
            let st = crate::text::TextStyle::new(crate::ui::ICON, 15.0, 400);
            fonts.draw(pm, g, &st, x + 18.0, cy, p.fg, None);
            let tx = x + 46.0;
            let tw = w - 46.0 - 58.0;
            if tw > 10.0 {
                canvas::fill_round(pm, tx, cy - 3.0, tw, 6.0, 3.0, p.fg.alpha(0.16), Transform::identity());
                canvas::fill_round(pm, tx, cy - 3.0, (tw * v.clamp(0.0, 1.0)).max(6.0), 6.0, 3.0, if muted { p.muted } else { p.fg }, Transform::identity());
            }
            let t = if muted { "MUTE".to_owned() } else { format!("{}%", (v * 100.0).round() as i32) };
            let ts = crate::text::TextStyle::new("OpenMono", 12.0 * pt(), 500).tnum(true);
            let tw2 = fonts.measure(&t, &ts);
            fonts.draw(pm, &t, &ts, x + w - 16.0 - tw2, cy, p.muted, None);
            return;
        }
        if let Some(to) = &self.toast {
            let dx = self.swipe_dx.value(now);
            let x = x + dx;
            let a = (1.0 - dx.abs() / (w * 0.5)).clamp(0.15, 1.0);
            let mut p = p;
            p.fg = p.fg.alpha(a);
            p.muted = p.muted.alpha(a);
            // a Mac banner's type: 13 pt semibold title, 13 pt body, 11 pt app name above
            let face = self.theme.world.text;
            let ts = crate::text::TextStyle::new(face, 13.0 * pt(), 600);
            let bs = crate::text::TextStyle::new(face, 13.0 * pt(), 400);
            let ls = crate::text::TextStyle::new(face, 11.0 * pt(), 500);
            let st = crate::text::TextStyle::new(crate::ui::ICON, 16.0, 400);
            canvas::fill_round(pm, x + 12.0, cy - 16.0, 32.0, 32.0, 16.0, p.fg.alpha(0.10), Transform::identity());
            let gw = fonts.measure(&to.glyph, &st);
            fonts.draw(pm, &to.glyph, &st, x + 28.0 - gw / 2.0, cy, p.fg, None);
            if !self.queue.is_empty() {
                // "+N": more notifications wait behind this one
                let ns = crate::text::TextStyle::new("OpenMono", 9.0, 800);
                let s = format!("+{}", self.queue.len());
                let nw = fonts.measure(&s, &ns) + 8.0;
                canvas::fill_round(pm, x + 38.0 - nw / 2.0, cy + 6.0, nw, 13.0, 6.5, p.fg, Transform::identity());
                fonts.draw(pm, &s, &ns, x + 38.0 - nw / 2.0 + 4.0, cy + 12.5, p.bg, None);
            }
            let tw = w - TOAST_TEXT_X - 14.0 - toast_right(to);
            let body = wrap(fonts, &to.body.replace('\n', " "), &bs, tw, 2);
            let mut rows: Vec<(&str, &crate::text::TextStyle, canvas::Rgba)> = Vec::new();
            if !to.label.is_empty() {
                rows.push((&to.label, &ls, p.muted));
            }
            rows.push((&to.title, &ts, p.fg));
            for l in &body {
                rows.push((l, &bs, p.fg.alpha(0.82)));
            }
            let mut ry = cy - rows.len() as f32 * TOAST_ROW / 2.0 + TOAST_ROW / 2.0;
            for (text, style, col) in rows {
                fonts.draw_elided(pm, text, style, x + TOAST_TEXT_X, ry, col, tw);
                ry += TOAST_ROW;
            }
            if let Some((_, label)) = &to.action {
                let bx = x + w - 16.0 - 86.0;
                canvas::fill_round(pm, bx, cy - 14.0, 86.0, 28.0, 14.0, p.fg, Transform::identity());
                let lw = fonts.measure(label, &bs);
                fonts.draw_elided(pm, label, &bs, bx + (86.0 - lw.min(76.0)) / 2.0, cy, p.bg, 76.0);
            } else if let Some(v) = to.ring {
                let rcx = x + w - 34.0;
                ring(pm, rcx, cy, 13.0, v, p.fg);
            }
            return;
        }
        if self.peek && w > 300.0 {
            let a = ((w - 300.0) / 120.0).clamp(0.0, 1.0);
            let big = 24.0;
            dot::draw_ratio(pm, &self.clock, big, 0.1, (x + 24.0).round(), (cy - 18.0).round(), p.fg.alpha(a));
            let ds = crate::text::TextStyle::new("OpenMono", 12.0 * pt(), 400);
            fonts.draw(pm, &self.date, &ds, x + 24.0, cy + 17.0, p.muted.alpha(a), None);
            if let Some(md) = &self.media {
                let mut right = x + w - 20.0;
                if let Some(art) = &self.art {
                    let ax = right - art.width() as f32;
                    let paint = tiny_skia::PixmapPaint { opacity: a, ..Default::default() };
                    pm.draw_pixmap(ax as i32, (cy - art.height() as f32 / 2.0) as i32, art.as_ref(), &paint, Transform::identity(), None);
                    right = ax - 12.0;
                }
                let cw = 200.0f32.min(right - x - 150.0).max(40.0);
                let ts = crate::text::TextStyle::new("OpenMono", 12.5 * pt(), 600);
                let as_ = crate::text::TextStyle::new("OpenMono", 11.0 * pt(), 400);
                let tw = fonts.measure(&md.title, &ts).min(cw);
                fonts.draw_elided(pm, &md.title, &ts, right - tw, cy - 13.0, p.fg.alpha(a), cw);
                let (sub, c) = if md.line.is_empty() { (&md.artist, p.muted) } else { (&md.line, p.fg.alpha(0.78)) };
                let aw = fonts.measure(sub, &as_).min(cw);
                fonts.draw_elided(pm, sub, &as_, right - aw, cy + 3.0, c.alpha(a), cw);
                let bw = cw.min(140.0);
                canvas::fill_round(pm, right - bw, cy + 15.0, bw, 3.0, 1.5, p.fg.alpha(0.15 * a), Transform::identity());
                canvas::fill_round(pm, right - bw, cy + 15.0, bw * md.pos.clamp(0.0, 1.0), 3.0, 1.5, p.fg.alpha(a), Transform::identity());
            }
            return;
        }
        let size = 14.0;
        let tw = dot::width(&self.clock, size);
        let md = self.media.as_ref().filter(|m| m.playing);
        let off = if md.is_some() { DOT_W } else { 0.0 };
        if let Some(md) = md
            && w > tw + 8.0 + off * 0.6
        {
            let ax = x + 8.0 + 16.5;
            ring_w(pm, ax, cy, 15.5, md.pos, p.fg, 2.0);
            if let Some(a) = &self.art_dot {
                pm.draw_pixmap((ax - a.width() as f32 / 2.0).round() as i32, (cy - a.height() as f32 / 2.0).round() as i32, a.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
            } else {
                let st = crate::text::TextStyle::new(crate::ui::ICON, 13.0, 400);
                let gw = fonts.measure("\u{f075a}", &st);
                fonts.draw(pm, "\u{f075a}", &st, ax - gw / 2.0, cy, p.fg, None);
            }
        }
        if w > tw + 8.0 + off {
            let x0 = (x + off + (w - off - tw) / 2.0).round();
            let y0 = (cy - dot::height(size) / 2.0).round();
            let t = self.flip.value(now);
            if t >= 1.0 || self.prev_clock.chars().count() != self.clock.chars().count() {
                dot::draw(pm, &self.clock, size, x0, y0, p.fg);
            } else {
                let lift = dot::height(size) + 6.0;
                let mut cx = x0;
                let (mut ab, mut bb) = ([0u8; 4], [0u8; 4]);
                for (a, b) in self.prev_clock.chars().zip(self.clock.chars()) {
                    let s = &*b.encode_utf8(&mut bb);
                    let cw = dot::char_width(b, size);
                    if a == b {
                        dot::draw(pm, s, size, cx, y0, p.fg);
                    } else {
                        dot::draw_clipped(pm, a.encode_utf8(&mut ab), size, cx, y0 - t * lift, p.fg.alpha((1.0 - t).clamp(0.0, 1.0)), y0 - 1.0, y0 + dot::height(size) + 1.0);
                        dot::draw_clipped(pm, s, size, cx, y0 + (1.0 - t) * lift, p.fg.alpha(t.clamp(0.0, 1.0)), y0 - 1.0, y0 + dot::height(size) + 1.0);
                    }
                    cx += cw + dot::pitch(size);
                }
            }
        }
    }

    pub fn warm(&mut self, fonts: &mut Fonts, m: &Model, now: Instant) {
        let keep = (self.page, self.content_h, std::mem::take(&mut self.hits));
        for p in ["main", "wifi", "bt", "audio", "power", "cal", "notif", "clip", "settings", "battery", "record"] {
            self.page = p;
            self.render_content(fonts, m, now);
        }
        self.page = keep.0;
        self.content_h = keep.1;
        self.hits = keep.2;
        self.content_dirty = true;
        // the toast faces, so the first notification draws without a stall
        for w in [600, 400] {
            let st = crate::text::TextStyle::new(self.theme.world.text, 13.0 * pt(), w);
            let _ = fonts.measure("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", &st);
        }
    }
}
