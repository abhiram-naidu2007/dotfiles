//! The pointer and the keyboard on the island.
use super::*;

impl Island {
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

    pub(super) fn focusable(&self) -> Vec<&Hit> {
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
