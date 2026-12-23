use super::*;

pub(super) struct Side {
    name: String,
    pub(super) bar: bar::Bar,
    pub(super) surf: disp::Surface,
}

impl App {
    pub(super) fn sync_screens(&mut self, now: Instant) {
        let screens = self.disp.screens();
        let Some((main, w, h)) = screens.first().cloned() else { return };
        self.main_out = main;
        self.wm.screen = (w as i64, h as i64);
        let lost = !self.disp.alive(&self.bar_s);
        if lost || w != self.sw {
            self.sw = w;
            self.bar.resize(w);
            self.new_bar();
        }
        let x = (w.saturating_sub(island::SURF_W) / 2) as i16;
        if self.disp.alive(&self.isl_s) {
            self.disp.move_window(&self.isl_s, x, 0);
        } else if let Ok(ns) = self.disp.create_surface(x, 0, island::SURF_W, island::SURF_H, "loka-island") {
            let old = std::mem::replace(&mut self.isl_s, ns);
            self.disp.destroy(old);
            self.grabbed = false;
            self.pointer = false;
        }
        self.isl.mark();
        for s in std::mem::take(&mut self.sides) {
            let same = screens[1..].iter().any(|(n, w, _)| *n == s.name && *w == s.surf.width);
            if same && self.disp.alive(&s.surf) {
                self.sides.push(s);
            } else {
                self.disp.destroy(s.surf);
            }
        }
        for (name, w, _) in &screens[1..] {
            if self.sides.iter().any(|s| s.name == *name) {
                continue;
            }
            let bar = bar::Bar::new(*w, self.bar.theme().clone());
            if let Ok(surf) = self.disp.create_surface_on(0, 0, *w, bar.height(), "loka", Some(name)) {
                self.sides.push(Side { name: name.clone(), bar, surf });
            }
        }
        if self.wm.connected() {
            self.sync_wm(now);
        }
    }

    pub(super) fn new_bar(&mut self) {
        if let Ok(ns) = self.disp.create_surface(0, 0, self.sw, self.bar.height(), "loka") {
            let old = std::mem::replace(&mut self.bar_s, ns);
            if self.coffee.is_some() {
                self.disp.set_inhibit(old.id, false);
                self.disp.set_inhibit(self.bar_s.id, true);
            }
            self.disp.destroy(old);
            self.bar.mark_dirty();
        }
    }

    pub(super) fn sync_sides(&mut self, now: Instant) {
        for s in &mut self.sides {
            let (ws, active, urgent) = self.wm.workspaces_on(&s.name);
            s.bar.set_workspaces(ws, active, now);
            s.bar.set_urgent(urgent);
            let f = self.wm.focus_on(&s.name);
            s.bar.set_focus(&f.title, &f.class, f.fullscreen);
        }
    }

    pub(super) fn theme_sides(&mut self, t: &theme::Theme, now: Instant) {
        let mut stale = false;
        for s in &mut self.sides {
            s.bar.set_theme(t.clone());
            stale |= s.bar.height() != s.surf.height;
        }
        if stale {
            for s in std::mem::take(&mut self.sides) {
                self.disp.destroy(s.surf);
            }
            self.sync_screens(now);
        }
    }

    pub(super) fn mirror_sides(&mut self, now: Instant) -> bool {
        let mut dirty = false;
        for s in &mut self.sides {
            s.bar.mirror(&self.bar, &self.m.clock);
            dirty |= s.bar.needs_frame(now);
        }
        dirty
    }

    pub(super) fn draw_sides(&mut self, now: Instant) -> disp::Result<bool> {
        let mut drew = false;
        for s in &mut self.sides {
            if s.bar.needs_frame(now) {
                let d = s.bar.render(&mut s.surf.pixmap, &mut self.fonts, &mut self.icons, now);
                self.disp.present(&mut s.surf, d)?;
                self.disp.set_input_region(&s.surf, s.bar.input_rects())?;
                drew = true;
            }
        }
        Ok(drew)
    }

    pub(super) fn side(&mut self, id: u32) -> Option<&mut Side> {
        self.sides.iter_mut().find(|s| s.surf.id == id)
    }

    pub(super) fn bar_click(&mut self, r: Option<bar::Click>, on: Option<String>, now: Instant) {
        match r {
            Some(bar::Click::Wm(crate::niri::Action::Workspace(n))) if !self.sides.is_empty() => {
                let out = on.unwrap_or_else(|| self.main_out.clone());
                self.wm.act(crate::niri::Action::WorkspaceOn(out, n));
            }
            Some(bar::Click::Wm(a)) => self.wm.act(a),
            Some(bar::Click::Page(p)) => self.toggle_page(p, now),
            Some(bar::Click::Record) => self.act(Act::Record, now),
            Some(bar::Click::FocusStop) => self.focus_end(false, now),
            Some(bar::Click::TrayMenu(key, x)) => {
                self.menu_x = x;
                crate::tray::fetch_menu(key, self.hub.waker());
            }
            None => {}
        }
    }

    pub(super) fn side_press(&mut self, id: u32, x: f32, y: f32, b: u8, now: Instant) {
        let Some(s) = self.side(id) else { return };
        let (r, name) = (s.bar.click(x, y, b, now), s.name.clone());
        self.bar_click(r, Some(name), now);
    }
}
