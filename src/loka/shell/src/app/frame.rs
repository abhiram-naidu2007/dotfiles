//! Drawing a frame, and the keyboard grabs the open surfaces need.
use super::*;

impl App {
    pub(super) fn frame(&mut self, now: Instant) -> disp::Result<()> {
        let t0 = Instant::now();
        let mut drew = false;
        self.bar.set_open_page(if self.isl.expanded { Some(self.isl.page) } else { None });
        self.sync_quiet();
        if self.bar.needs_frame(now) {
            let d = self.bar.render(&mut self.bar_s.pixmap, &mut self.fonts, &mut self.icons, now);
            self.disp.present(&mut self.bar_s, d)?;
            self.disp.set_input_region(&self.bar_s, self.bar.input_rects())?;
            drew = true;
        }
        drew |= self.draw_sides(now)?;
        if self.isl.needs_frame(now) {
            self.isl.last_content_ms = 0.0;
            let ta = Instant::now();
            let d = self.isl.render(&mut self.isl_s.pixmap, &mut self.fonts, &self.m, now);
            let tb = Instant::now();
            self.disp.present(&mut self.isl_s, d)?;
            self.disp.set_input_region(&self.isl_s, &self.isl.input_rects(now))?;
            let tc = Instant::now();
            drew = true;
            if self.stats_log && (tc - ta).as_secs_f32() > 0.007 {
                eprintln!(
                    "loka: slow island frame page={} content {:.2} draw {:.2} present {:.2} ms",
                    self.isl.page,
                    self.isl.last_content_ms,
                    (tb - ta).as_secs_f32() * 1000.0 - self.isl.last_content_ms,
                    (tc - tb).as_secs_f32() * 1000.0
                );
            }
        }
        let th = self.isl.pal;
        if let Some((m, s, dirty)) = self.menu.as_mut()
            && *dirty {
                let d = m.render(&mut s.pixmap, &mut self.fonts, &th);
                self.disp.present(s, d)?;
                *dirty = false;
                drew = true;
            }
        if self.walls.needs_frame(now) {
            if let Some(ws) = self.walls_s.as_mut() {
                let d = self.walls.render(&mut ws.pixmap, &mut self.fonts, now);
                self.disp.present(ws, d)?;
            }
            drew = true;
        }
        if drew {
            let dt = t0.elapsed();
            self.worst = self.worst.max(dt);
            self.frames += 1;
            self.last_frame = now;
            if self.stats_log {
                self.times.push(dt.as_secs_f32() * 1000.0);
                if self.times.len() >= 120 {
                    let mut t = std::mem::take(&mut self.times);
                    t.sort_by(|a, b| a.total_cmp(b));
                    let p = |q: f32| t[((t.len() - 1) as f32 * q) as usize];
                    eprintln!("loka: frames {} p50 {:.2} p99 {:.2} max {:.2} ms", self.frames, p(0.5), p(0.99), t[t.len() - 1]);
                }
            }
        }
        Ok(())
    }

    pub(super) fn ensure_grabs(&mut self) {
        if let Some((_, s, _)) = &self.menu {
            if !self.pointer {
                self.pointer = self.disp.grab_pointer(s);
                if std::env::var_os("LOKA_DEBUG").is_some() {
                    eprintln!("loka: menu pointer grab {}", self.pointer);
                }
            }
            if !self.grabbed {
                self.grabbed = self.disp.grab_keyboard(s);
                if std::env::var_os("LOKA_DEBUG").is_some() {
                    eprintln!("loka: menu keyboard grab {}", self.grabbed);
                }
            }
        } else if self.walls.open {
            if !self.grabbed
                && let Some(ws) = &self.walls_s {
                    self.grabbed = self.disp.grab_keyboard(ws);
                }
        } else if self.isl.expanded {
            if !self.grabbed {
                self.grabbed = self.disp.grab_keyboard(&self.isl_s);
            }
            if !self.pointer {
                self.pointer = self.disp.grab_pointer(&self.isl_s);
            }
        } else {
            if !self.m.clip_thumbs.is_empty() {
                self.m.clip_thumbs.clear();
                self.m.clip_thumbs.shrink_to_fit();
            }
            if self.grabbed {
                self.disp.ungrab_keyboard();
                self.grabbed = false;
            }
            if self.pointer {
                self.disp.ungrab_pointer();
                self.pointer = false;
            }
        }
    }
}
