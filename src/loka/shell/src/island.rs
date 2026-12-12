use std::time::{Duration, Instant};

use tiny_skia::{FillRule, PathBuilder, Pixmap, Transform};

use crate::anim::{self, Ease, Spring, Tween};
use crate::canvas::{self, IRect};
use crate::dot;
use crate::model::Model;
use crate::text::Fonts;
use crate::theme::{Island as Pal, Theme};
use crate::ui::{Act, Hit, Slider, Ui};

const DOT_W: f32 = 38.0;

pub const SURF_W: u16 = 600;
pub const SURF_H: u16 = 800;
const PANEL_W: f32 = 540.0;
/// Content can be taller than the panel; the rest is reached by scrolling.
const CONTENT_H: u32 = 2000;
const PILL_H: f32 = 28.0;            // the bar's height: the clock sits in the strip
const FLARE: f32 = 12.0;
const PAD: f32 = 18.0;
const HOT_W: f32 = 160.0;
/// Where a toast's text starts (after the round glyph) and the height of one line of it.
const TOAST_TEXT_X: f32 = 54.0;
const TOAST_ROW: f32 = 19.0;
use crate::bar::PT;

/// Room kept on the right of a toast for its button or ring.
fn toast_right(to: &Toast) -> f32 {
    if to.action.is_some() { 96.0 } else if to.ring.is_some() { 44.0 } else { 0.0 }
}

/// `text` broken at spaces into at most `max` lines of `width`; the last line keeps the rest
/// (draw_elided ends it with an ellipsis if it is still too long).
fn wrap(fonts: &mut Fonts, text: &str, st: &crate::text::TextStyle, width: f32, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let words: Vec<&str> = text.split_whitespace().collect();
    for (i, wd) in words.iter().enumerate() {
        let next = if cur.is_empty() { (*wd).to_owned() } else { format!("{cur} {wd}") };
        if cur.is_empty() || fonts.measure(&next, st) <= width {
            cur = next;
        } else {
            lines.push(std::mem::take(&mut cur));
            if lines.len() == max - 1 {
                cur = words[i..].join(" ");
                break;
            }
            cur = (*wd).to_owned();
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub glyph: String,
    pub label: String,
    pub title: String,
    pub body: String,
    pub ring: Option<f32>,
    pub notif: Option<u32>,
    pub action: Option<(String, String)>,
    pub default_action: bool,
    pub force: bool,
    pub until: Instant,
}

impl Toast {
    pub fn plain(glyph: &str, label: &str, title: &str, ring: Option<f32>, until: Instant) -> Self {
        Self {
            glyph: glyph.into(),
            label: label.into(),
            title: title.into(),
            body: String::new(),
            ring,
            notif: None,
            action: None,
            default_action: false,
            force: false,
            until,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub pos: f32,
    pub playing: bool,
    pub line: String,
}

pub enum Ev {
    Act(Act),
    Set(Slider, f32),
    Step(Slider, f32),
}

pub struct Island {
    pub pal: Pal,
    /// Palette before the last theme change, faded out over 300 ms.
    pal_from: Pal,
    pal_t: Tween,
    /// The page shown before `go`, cross-faded out while the new one fades in.
    old: Option<(Pixmap, f32)>,
    swap: Tween,
    pub theme: Theme,
    pub expanded: bool,
    pub page: &'static str,
    pub root: &'static str,
    w: Spring,
    h: Spring,
    fade: Tween,
    content: Pixmap,
    content_h: f32,
    content_dirty: bool,
    pub hits: Vec<Hit>,
    hover: u64,
    /// Hover highlight: fades in on `hover`, out on `prev_hover`.
    hover_k: Tween,
    prev_hover: u64,
    prev_k: Tween,
    drag: Option<Hit>,
    dirty: bool,
    pub osd: Option<(&'static str, f32, bool, Instant)>,
    pub toast: Option<Toast>,
    clock: String,
    last_box: IRect,
    pub last_content_ms: f32,
    prev_clock: String,
    flip: Tween,
    pub peek: bool,
    armed: bool,
    enter_pt: Option<(f32, f32)>,
    rearm_at: Option<Instant>,
    pub date: String,
    pub media: Option<NowPlaying>,
    pub art: Option<Pixmap>,
    pub art_dot: Option<Pixmap>,
    pub focus: Option<u64>,
    hidden: bool,
    stow: Tween,
    /// When the pointer came onto a toast: the toast does not expire while it is read.
    toast_pause: Option<Instant>,
    /// A toast being dragged sideways: where the press started, and the offset (springs back).
    swipe: Option<f32>,
    swipe_dx: Tween,
    /// How far the panel content is scrolled (px), on a spring.
    scroll: Spring,
    press_key: u64,
    press_t: Tween,
    /// Notifications waiting for the toast slot: (toast, how long it shows, arrival).
    queue: std::collections::VecDeque<(Toast, Duration, Instant)>,
}

/// The pill and the panel move on springs: about 0.42 s, a slight swing past the target
/// (damping 0.82). Reopening while it closes keeps the speed it has.
fn spring(v: f32) -> Spring {
    Spring::new(v, 0.42, 0.82)
}

impl Island {
    pub fn new(theme: Theme) -> Self {
        let pal = Pal::from(&theme);
        Self {
            pal,
            pal_from: pal,
            pal_t: Tween::fixed(1.0),
            old: None,
            swap: Tween::fixed(1.0),
            theme,
            expanded: false,
            page: "main",
            root: "main",
            w: spring(96.0),
            h: spring(PILL_H),
            fade: Tween::fixed(0.0),
            content: Pixmap::new(PANEL_W as u32, CONTENT_H).expect("content buffer"),
            content_h: 0.0,
            content_dirty: true,
            hits: Vec::new(),
            hover: 0,
            hover_k: Tween::fixed(0.0),
            prev_hover: 0,
            prev_k: Tween::fixed(0.0),
            drag: None,
            dirty: true,
            osd: None,
            toast: None,
            clock: String::new(),
            last_box: IRect::new(0, 0, SURF_W as i32, SURF_H as i32),
            last_content_ms: 0.0,
            prev_clock: String::new(),
            flip: Tween::fixed(1.0),
            peek: false,
            armed: true,
            enter_pt: None,
            rearm_at: None,
            date: String::new(),
            media: None,
            art: None,
            art_dot: None,
            focus: None,
            hidden: false,
            stow: Tween::fixed(0.0),
            toast_pause: None,
            swipe: None,
            swipe_dx: Tween::fixed(0.0),
            scroll: Spring::new(0.0, 0.35, 1.0),
            press_key: 0,
            press_t: Tween::fixed(0.0),
            queue: std::collections::VecDeque::new(),
        }
    }

    fn playing(&self) -> bool {
        self.media.as_ref().is_some_and(|m| m.playing)
    }

    pub fn retarget_now(&mut self) {
        let now = Instant::now();
        if !self.expanded {
            self.retarget(now);
        }
    }

    fn stowed(&self) -> bool {
        self.hidden && !self.expanded && !self.peek && self.osd.is_none() && self.toast.is_none()
    }

    pub fn set_hidden(&mut self, hidden: bool, now: Instant) {
        if self.hidden == hidden {
            return;
        }
        self.hidden = hidden;
        if hidden {
            self.toast = self.toast.take().filter(|t| t.force);
        }
        self.retarget(now);
    }

    pub fn set_theme(&mut self, t: Theme) {
        let now = Instant::now();
        self.pal_from = self.pal_at(now);
        self.pal = Pal::from(&t);
        self.pal_t = Tween::fixed(0.0);
        self.pal_t.set(1.0, now, Duration::from_millis(300), Ease::InOutSine);
        self.theme = t;
        self.content_dirty = true;
        self.dirty = true;
    }

    pub fn mark(&mut self) {
        self.content_dirty = true;
        self.dirty = true;
    }

    pub fn animating(&self, now: Instant) -> bool {
        self.w.running(now) || self.h.running(now) || self.fade.running(now) || self.flip.running(now) || self.stow.running(now) || self.hovering(now) || self.pal_t.running(now) || self.swap.running(now) || self.scroll.running(now) || self.swipe_dx.running(now)
    }

    fn hovering(&self, now: Instant) -> bool {
        self.expanded && (self.hover_k.running(now) || self.prev_k.running(now) || self.press_t.running(now))
    }

    fn set_hover(&mut self, key: u64, now: Instant) {
        if key == self.hover {
            return;
        }
        self.prev_k = Tween::fixed(self.hover_k.value(now));
        self.prev_k.go(0.0, now, anim::FADE);
        self.prev_hover = self.hover;
        self.hover_k = Tween::fixed(0.0);
        self.hover_k.go(1.0, now, anim::FADE);
        self.hover = key;
        self.mark();
    }

    pub fn needs_frame(&self, now: Instant) -> bool {
        self.dirty || self.animating(now)
    }

    pub fn next_wake(&self, now: Instant) -> Option<Instant> {
        let mut t: Option<Instant> = None;
        if let Some((_, _, _, at)) = self.osd {
            t = Some(at);
        }
        if let Some(to) = &self.toast
            && self.toast_pause.is_none() {
                t = Some(t.map_or(to.until, |x| x.min(to.until)));
            }
        if let Some(at) = self.rearm_at {
            t = Some(t.map_or(at, |x| x.min(at)));
        }
        if self.toast.is_none() && !self.expanded && !self.queue.is_empty() {
            // a short breath after the panel closes before the next toast
            let at = now + Duration::from_millis(260);
            t = Some(t.map_or(at, |x| x.min(at)));
        }
        t.map(|x| x.max(now))
    }

    pub fn tick(&mut self, now: Instant, clock: &str) {
        if self.rearm_at.is_some_and(|t| now >= t) {
            self.rearm_at = None;
            self.armed = true;
        }
        if let Some((_, _, _, at)) = self.osd
            && now >= at {
                self.osd = None;
                self.retarget(now);
            }
        if let Some(Toast { until: at, .. }) = &self.toast
            && self.toast_pause.is_none()
            && now >= *at {
                self.toast = None;
                self.retarget(now);
            }
        self.next_toast(now);
        if clock != self.clock {
            if !self.clock.is_empty() {
                self.prev_clock = std::mem::take(&mut self.clock);
                self.flip = Tween::fixed(0.0);
                self.flip.set(1.0, now, Duration::from_millis(420), Ease::OutBack(1.4));
            }
            self.clock = clock.to_owned();
            self.retarget(now);
            self.dirty = true;
        }
    }

    fn collapsed_size(&self) -> (f32, f32) {
        if self.peek && self.osd.is_none() && self.toast.is_none() {
            return (420.0, 72.0);
        }
        if self.osd.is_some() {
            return (300.0, PILL_H);
        }
        if let Some(to) = &self.toast {
            // sized from the text before it is shaped: an average advance per character
            let adv = if self.theme.world.text.contains("Mono") { 8.8 } else { 7.4 };
            let body_n = to.body.chars().count() as f32;
            let n = to.title.chars().count().max(to.label.chars().count()) as f32;
            let extra = toast_right(to);
            let w = (n.max(body_n.min(60.0)) * adv + TOAST_TEXT_X + 14.0 + extra).clamp(260.0, 520.0);
            let lines = if to.body.is_empty() { 0.0 } else { (body_n * adv / (w - TOAST_TEXT_X - 14.0 - extra)).ceil().clamp(1.0, 2.0) };
            let rows = lines + 1.0 + if to.label.is_empty() { 0.0 } else { 1.0 };
            return (w, (rows * TOAST_ROW + 22.0).max(56.0));
        }
        (dot::width(&self.clock, 14.0) + 36.0 + if self.playing() { DOT_W } else { 0.0 }, PILL_H)
    }

    /// Growing uses the open spring (a slight swing); shrinking a quicker one that lands
    /// without passing the target, so closing feels snappier than opening.
    fn size_to(&mut self, w: f32, h: f32, now: Instant) {
        for (s, to) in [(&mut self.w, w), (&mut self.h, h)] {
            if to >= s.value(now) {
                s.set_with(to, now, 0.42, 0.82);
            } else {
                s.set_with(to, now, 0.30, 1.0);
            }
        }
    }

    fn retarget(&mut self, now: Instant) {
        if self.expanded {
            let h = (self.content_h + PAD * 2.0).min(SURF_H as f32 - 2.0);
            self.size_to(PANEL_W, h, now);
            self.fade.go(1.0, now, anim::FADE);
        } else {
            let (w, h) = self.collapsed_size();
            self.size_to(w, h, now);
            self.fade.go(0.0, now, anim::FADE);
        }
        let stow = if self.stowed() { 1.0 } else { 0.0 };
        self.stow.go(stow, now, anim::SLOW);
        self.dirty = true;
    }

    pub fn open(&mut self, page: &'static str, now: Instant) {
        self.peek = false;
        self.scroll.snap(0.0);
        self.focus = None;
        if self.expanded && self.page == page {
            self.close(now);
            return;
        }
        if !self.expanded {
            crate::sound::play("open");
        }
        self.page = page;
        self.root = page;
        self.expanded = true;
        self.content_dirty = true;
        self.retarget(now);
    }

    pub fn go(&mut self, page: &'static str, now: Instant) {
        self.focus = None;
        self.scroll.snap(0.0);
        if self.expanded && page != self.page {
            self.old = Some((self.content.clone(), self.content_h));
            self.swap = Tween::fixed(0.0);
            self.swap.set(1.0, now, Duration::from_millis(200), Ease::OutCubic);
        }
        self.page = page;
        self.content_dirty = true;
        self.retarget(now);
    }

    pub fn close(&mut self, now: Instant) {
        if self.expanded {
            crate::sound::play("close");
            self.expanded = false;
            self.drag = None;
            self.retarget(now);
        }
    }

    pub fn show_osd(&mut self, kind: &'static str, v: f32, muted: bool, now: Instant) {
        if self.expanded {
            return;
        }
        self.osd = Some((kind, v, muted, now + Duration::from_millis(1400)));
        self.retarget(now);
    }

    pub fn show_toast(&mut self, title: &str, body: &str, secs: u64, now: Instant) {
        let mut t = Toast::plain("\u{f009a}", "", title, None, now + Duration::from_secs(secs));
        t.body = body.into();
        t.force = true;
        self.show(t, now);
    }

    pub fn show(&mut self, t: Toast, now: Instant) {
        if self.hidden && !t.force {
            return;
        }
        if t.notif.is_some() {
            // the same notification again: update it where it is
            if let Some(cur) = self.toast.as_mut().filter(|c| c.notif == t.notif) {
                *cur = t;
                self.dirty = true;
                return;
            }
            if let Some((q, ..)) = self.queue.iter_mut().find(|(q, ..)| q.notif == t.notif) {
                *q = t;
                return;
            }
            // a notification is showing, or the panel is open: wait for the slot. A
            // critical one goes first. The one on screen gets 2 s more at most, so a burst
            // moves along instead of piling up.
            let busy = self.expanded || self.toast.as_ref().is_some_and(|c| c.notif.is_some());
            if busy {
                let dur = t.until.saturating_duration_since(now);
                if t.force {
                    // ahead of ordinary ones, behind earlier critical ones
                    let at = self.queue.iter().position(|(q, ..)| !q.force).unwrap_or(self.queue.len());
                    self.queue.insert(at, (t, dur, now));
                } else {
                    self.queue.push_back((t, dur, now));
                }
                while self.queue.len() > 8 {
                    self.queue.pop_back();
                }
                if let Some(cur) = self.toast.as_mut() {
                    cur.until = cur.until.min(now + Duration::from_secs(2));
                }
                self.dirty = true;
                return;
            }
        } else if self.expanded {
            self.close(now);
        }
        self.peek = false;
        self.toast = Some(t);
        self.retarget(now);
    }

    /// Next waiting notification into the empty slot; ones older than 60 s are dropped.
    fn next_toast(&mut self, now: Instant) {
        if self.toast.is_some() || self.expanded || self.osd.is_some() {
            return;
        }
        while let Some((mut t, dur, at)) = self.queue.pop_front() {
            if now.saturating_duration_since(at) > Duration::from_secs(60) {
                continue;
            }
            if self.hidden && !t.force {
                continue;
            }
            t.until = now + dur.max(Duration::from_secs(3));
            self.peek = false;
            self.toast = Some(t);
            self.toast_pause = None;
            self.retarget(now);
            return;
        }
    }

    fn panel_rect(&self, now: Instant) -> (f32, f32, f32) {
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

    fn draw_shape(&self, pm: &mut Pixmap, x: f32, w: f32, h: f32, full_h: f32) {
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

    fn render_content(&mut self, fonts: &mut Fonts, m: &Model, now: Instant) {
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

    fn pal_at(&self, now: Instant) -> Pal {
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

    fn render_inner(&mut self, pm: &mut Pixmap, fonts: &mut Fonts, m: &Model, now: Instant) -> IRect {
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
    fn draw_collapsed(&self, pm: &mut Pixmap, fonts: &mut Fonts, x: f32, w: f32, h: f32, oy: f32, now: Instant) {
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
            let ts = crate::text::TextStyle::new("OpenMono", 12.0 * PT, 500).tnum(true);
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
            let ts = crate::text::TextStyle::new(face, 13.0 * PT, 600);
            let bs = crate::text::TextStyle::new(face, 13.0 * PT, 400);
            let ls = crate::text::TextStyle::new(face, 11.0 * PT, 500);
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
            let ds = crate::text::TextStyle::new("OpenMono", 12.0 * PT, 400);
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
                let ts = crate::text::TextStyle::new("OpenMono", 12.5 * PT, 600);
                let as_ = crate::text::TextStyle::new("OpenMono", 11.0 * PT, 400);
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

    pub fn motion(&mut self, x: f32, y: f32, now: Instant) -> Option<Ev> {
        if !self.expanded {
            if self.toast.is_some() {
                self.toast_pause.get_or_insert(now);
                if let Some(x0) = self.swipe {
                    self.swipe_dx = Tween::fixed(x - x0);
                    self.dirty = true;
                }
                return None;
            }
            if self.peek || self.osd.is_some() {
                return None;
            }
            let start = *self.enter_pt.get_or_insert((x, y));
            if !self.armed && (x - start.0).abs() + (y - start.1).abs() >= 12.0 {
                self.armed = true;
            }
            if self.armed {
                self.peek = true;
                self.rearm_at = None;
                self.retarget(now);
            }
            return None;
        }
        let (px, _, _) = self.panel_rect(now);
        let ox = px + (self.w.value(now) - PANEL_W) / 2.0;
        let (lx, ly) = (x - ox, y - PAD + self.scroll.value(now));
        if let Some(d) = &self.drag
            && let (Act::Slider(s), Some((tx, tw, max))) = (&d.act, d.track) {
                let v = ((lx - tx) / tw).clamp(0.0, 1.0) * max;
                return Some(Ev::Set(*s, v));
            }
        let key = self.hits.iter().rev().find(|h| h.rect.contains(lx, ly)).map(|h| h.key).unwrap_or(0);
        self.set_hover(key, now);
        None
    }

    pub fn leave_at(&mut self, now: Instant) {
        if let Some(p) = self.toast_pause.take()
            && let Some(to) = &mut self.toast {
                // the time read is given back, and at least 1.5 s to move away
                to.until = (to.until + (now - p)).max(now + Duration::from_millis(1500));
            }
        self.enter_pt = None;
        if self.peek {
            self.peek = false;
            self.armed = false;
            self.rearm_at = Some(now + Duration::from_millis(450));
            self.retarget(now);
        }
        self.leave(now);
    }

    pub fn leave(&mut self, now: Instant) {
        self.set_hover(0, now);
    }

    pub fn press(&mut self, x: f32, y: f32, button: u8, now: Instant) -> Option<Ev> {
        let (px, w, h) = self.panel_rect(now);
        if !self.expanded {
            // middle click dismisses a toast without opening anything
            if x >= px && x <= px + w && y <= h && button == 2 && self.toast.is_some() {
                self.toast = None;
                self.toast_pause = None;
                self.retarget(now);
                return None;
            }
            if x >= px && x <= px + w && y <= h && button == 1 && self.toast.is_some() {
                // the click happens on release, unless the toast was dragged away
                self.swipe = Some(x);
                self.swipe_dx = Tween::fixed(0.0);
                return None;
            }
            let inside = x >= px && x <= px + w && y <= h;
            if inside && self.toast.is_none() {
                let media = self.media.is_some();
                match button {
                    4 => return Some(Ev::Step(Slider::Volume, 0.05)),
                    5 => return Some(Ev::Step(Slider::Volume, -0.05)),
                    2 if media => return Some(Ev::Act(Act::Media("play"))),
                    3 if media => return Some(Ev::Act(Act::Media("next"))),
                    _ => {}
                }
            }
            if inside && button == 1 {
                return Some(Ev::Act(Act::Page("main")));
            }
            return None;
        }
        if x < px || x > px + w || y > h {
            return Some(Ev::Act(Act::Close));
        }
        let ox = px + (w - PANEL_W) / 2.0;
        let (lx, ly) = (x - ox, y - PAD + self.scroll.value(now));
        let hit = self.hits.iter().rev().find(|h| h.rect.contains(lx, ly)).cloned();
        if button == 4 || button == 5 {
            if let Some(Act::Slider(s)) = hit.as_ref().map(|h| &h.act) {
                return Some(Ev::Step(*s, if button == 4 { 0.05 } else { -0.05 }));
            }
            // the wheel elsewhere scrolls the page
            let view = (SURF_H as f32 - 2.0 - PAD * 2.0).min(self.h.target() - PAD * 2.0);
            let max = (self.content_h - view).max(0.0);
            let to = (self.scroll.target() + if button == 4 { -72.0 } else { 72.0 }).clamp(0.0, max);
            self.scroll.set(to, now);
            self.dirty = true;
            return None;
        }
        let hit = hit?;
        if let (Act::Slider(s), Some((tx, tw, max))) = (&hit.act, hit.track) {
            let v = ((lx - tx) / tw).clamp(0.0, 1.0) * max;
            let s = *s;
            self.drag = Some(hit);
            return Some(Ev::Set(s, v));
        }
        self.press_key = hit.key;
        self.press_t = Tween::fixed(1.0);
        self.press_t.set(0.0, now, Duration::from_millis(350), Ease::OutCubic);
        self.content_dirty = true;
        Some(Ev::Act(hit.act))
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
            let st = crate::text::TextStyle::new(self.theme.world.text, 13.0 * PT, w);
            let _ = fonts.measure("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", &st);
        }
    }

    fn focusable(&self) -> Vec<&Hit> {
        let mut v: Vec<&Hit> = Vec::new();
        for h in self.hits.iter() {
            if !matches!(h.act, Act::None) && !v.iter().any(|x| x.key == h.key) {
                v.push(h);
            }
        }
        v.sort_by_key(|a| (a.rect.y / 8, a.rect.x));
        v
    }

    pub fn move_focus(&mut self, d: i32) {
        let list = self.focusable();
        if list.is_empty() {
            return;
        }
        let n = list.len() as i32;
        let i = self.focus.and_then(|k| list.iter().position(|h| h.key == k)).map(|i| i as i32);
        let next = match i {
            Some(i) => (i + d).rem_euclid(n),
            None => if d > 0 { 0 } else { n - 1 },
        };
        self.focus = Some(list[next as usize].key);
        self.dirty = true;
    }

    pub fn focused(&self) -> Option<Hit> {
        let k = self.focus?;
        self.hits.iter().find(|h| h.key == k).cloned()
    }

    pub fn release(&mut self, x: f32, now: Instant) -> Option<Ev> {
        self.drag = None;
        let x0 = self.swipe.take()?;
        let dx = x - x0;
        let (px, w, _) = self.panel_rect(now);
        if dx.abs() > w * 0.35 {
            // dragged far enough: dismissed
            self.toast = None;
            self.toast_pause = None;
            self.swipe_dx = Tween::fixed(0.0);
            self.retarget(now);
            return None;
        }
        if dx.abs() >= 6.0 {
            self.swipe_dx.set(0.0, now, Duration::from_millis(260), Ease::OutCubic);
            self.dirty = true;
            return None;
        }
        self.swipe_dx = Tween::fixed(0.0);
        let to = self.toast.take()?;
        self.toast_pause = None;
        self.retarget(now);
        if let (Some(id), Some((key, _))) = (to.notif, &to.action)
            && x >= px + w - 110.0 {
                return Some(Ev::Act(Act::NotifAction(id, key.clone())));
            }
        if let (Some(id), true) = (to.notif, to.default_action) {
            return Some(Ev::Act(Act::NotifAction(id, "default".into())));
        }
        Some(Ev::Act(if to.notif.is_some() { Act::Page("notif") } else { Act::None }))
    }
}

fn ring(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, v: f32, c: crate::canvas::Rgba) {
    ring_w(pm, cx, cy, r, v, c, 3.0);
}

fn ring_w(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, v: f32, c: crate::canvas::Rgba, width: f32) {
    let track = tiny_skia::PathBuilder::from_circle(cx, cy, r);
    let stroke = tiny_skia::Stroke { width, line_cap: tiny_skia::LineCap::Round, ..tiny_skia::Stroke::default() };
    if let Some(t) = track {
        pm.stroke_path(&t, &canvas::paint(c.alpha(0.18)), &stroke, Transform::identity(), None);
    }
    let v = v.clamp(0.0, 1.0);
    if v <= 0.0 {
        return;
    }
    let mut pb = PathBuilder::new();
    let steps = (64.0 * v).ceil() as i32;
    for i in 0..=steps {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * v * i as f32 / steps as f32;
        let (px, py) = (cx + r * a.cos(), cy + r * a.sin());
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    if let Some(path) = pb.finish() {
        pm.stroke_path(&path, &canvas::paint(c), &stroke, Transform::identity(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island() -> (Island, Instant) {
        (Island::new(Theme::load()), Instant::now())
    }

    #[test]
    fn fullscreen_stows_to_a_top_strip() {
        let (mut i, now) = island();
        assert!(i.input_rects(now)[0].h > 1);
        i.set_hidden(true, now);
        let r = i.input_rects(now)[0];
        assert_eq!((r.y, r.h), (0, 1));
        assert!(r.w >= HOT_W as i32);
        assert_eq!(i.stow.value(now + Duration::from_secs(1)), 1.0);
        i.set_hidden(false, now);
        assert!(i.input_rects(now)[0].h > 1);
        assert_eq!(i.stow.value(now + Duration::from_secs(1)), 0.0);
    }

    #[test]
    fn fullscreen_drops_plain_toasts_and_keeps_forced_ones() {
        let (mut i, now) = island();
        i.show(Toast::plain("g", "Connected", "net", None, now + Duration::from_secs(2)), now);
        i.set_hidden(true, now);
        assert!(i.toast.is_none());
        i.show(Toast::plain("g", "Connected", "net", None, now + Duration::from_secs(2)), now);
        assert!(i.toast.is_none() && i.stowed());
        let mut t = Toast::plain("g", "Low battery", "9%", None, now + Duration::from_secs(2));
        t.force = true;
        i.show(t, now);
        assert!(i.toast.is_some() && !i.stowed());
        i.tick(now + Duration::from_secs(3), "");
        assert!(i.toast.is_none() && i.stowed());
    }

    #[test]
    fn pointer_and_keyboard_reveal_while_fullscreen() {
        let (mut i, now) = island();
        i.set_hidden(true, now);
        i.motion(300.0, 0.0, now);
        assert!(i.peek && !i.stowed());
        i.leave_at(now);
        assert!(i.stowed());
        i.open("main", now);
        assert!(i.expanded && !i.stowed());
        i.close(now);
        assert!(i.stowed());
        i.show_osd("vol", 0.5, false, now);
        assert!(!i.stowed());
    }
}
