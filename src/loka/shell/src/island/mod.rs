use std::time::{Duration, Instant};

use tiny_skia::{PathBuilder, Pixmap, Transform};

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
const PAD: f32 = 18.0;
const HOT_W: f32 = 160.0;
/// Where a toast's text starts (after the round glyph) and the height of one line of it.
const TOAST_TEXT_X: f32 = 54.0;
const TOAST_ROW: f32 = 19.0;
use crate::bar::pt;

mod draw;
mod input;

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
            let adv = 13.0 * pt() * if self.theme.world.text.contains("Mono") { 0.61 } else { 0.52 };
            let body_n = to.body.chars().count() as f32;
            let n = to.title.chars().count().max(to.label.chars().count()) as f32;
            let extra = toast_right(to);
            let w = (n.max(body_n.min(60.0)) * adv + TOAST_TEXT_X + 20.0 + extra).clamp(260.0, 520.0);
            let lines = if to.body.is_empty() { 0.0 } else { (body_n * adv / (w - TOAST_TEXT_X - 14.0 - extra) + 0.04).ceil().clamp(1.0, 2.0) };
            let rows = lines + 1.0 + if to.label.is_empty() { 0.0 } else { 1.0 };
            return (w, (rows * TOAST_ROW + 26.0).max(56.0));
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
            let cw = self.content.width();
            let ch = (self.content_h.ceil() as u32 + 4).clamp(1, self.content.height());
            let bytes = (cw as usize) * (ch as usize) * 4;
            let snap = tiny_skia::IntSize::from_wh(cw, ch)
                .and_then(|sz| tiny_skia::Pixmap::from_vec(self.content.data()[..bytes].to_vec(), sz));
            self.old = snap.map(|p| (p, self.content_h));
            self.swap = Tween::fixed(0.0);
            self.swap.set(1.0, now, Duration::from_millis(160), Ease::OutCubic);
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
