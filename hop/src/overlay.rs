//! One override-redirect window over the whole screen. Only the chips are part of its shape,
//! so everything between them stays visible and clickable; it never takes pointer input.

use std::time::Duration;

use tiny_skia::Pixmap;
use x11rb::connection::{Connection, RequestConnection as _};
use x11rb::wrapper::ConnectionExt as _;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use crate::look::{self, Look, Rgba};

pub struct Chip {
    pub cx: f32,
    pub cy: f32,
    pub label: String,
    /// how many leading letters of the label are already typed (drawn dim)
    pub typed: usize,
    pub caption: Option<String>,
    pub size: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub struct Key {
    pub sym: u32,
    pub shift: bool,
    pub ctrl: bool,
}

pub enum Input {
    Key(Key),
    Click { x: i32, y: i32 },
}

pub mod sym {
    pub const ESCAPE: u32 = 0xff1b;
    pub const RETURN: u32 = 0xff0d;
    pub const KP_ENTER: u32 = 0xff8d;
    pub const SPACE: u32 = 0x20;
    pub const BACKSPACE: u32 = 0xff08;
    pub const TAB: u32 = 0xff09;
    pub const LEFT: u32 = 0xff51;
    pub const UP: u32 = 0xff52;
    pub const RIGHT: u32 = 0xff53;
    pub const DOWN: u32 = 0xff54;
}

pub struct Overlay {
    pub conn: RustConnection,
    pub root: Window,
    pub width: u16,
    pub height: u16,
    win: Window,
    gc: Gcontext,
    mapped: bool,
    keymap: Vec<Keysym>,
    per: usize,
    min_kc: u8,
    pub look: Look,
}

type Res<T> = Result<T, Box<dyn std::error::Error>>;

impl Overlay {
    pub fn new() -> Res<Self> {
        let (conn, screen) = x11rb::connect(None)?;
        let s = &conn.setup().roots[screen];
        let (root, width, height) = (s.root, s.width_in_pixels, s.height_in_pixels);
        let visual = s
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| d.visuals.iter())
            .find(|v| v.class == VisualClass::TRUE_COLOR)
            .map(|v| v.visual_id)
            .ok_or("hop: the X server has no 32-bit visual")?;
        let cmap = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, cmap, root, visual)?;
        let win = conn.generate_id()?;
        let aux = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .colormap(cmap)
            .event_mask(EventMask::BUTTON_PRESS);
        conn.create_window(32, win, root, 0, 0, width, height, 0, WindowClass::INPUT_OUTPUT, visual, &aux)?;
        // name and class, so picom rules and `xprop` can tell what it is
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, b"hop")?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"hop\0Hop\0")?;
        // never take pointer input: clicks and the wheel reach the window underneath
        conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[])?;
        let gc = conn.generate_id()?;
        conn.create_gc(gc, win, &CreateGCAux::new())?;
        let min_kc = conn.setup().min_keycode;
        let max_kc = conn.setup().max_keycode;
        let km = conn.get_keyboard_mapping(min_kc, max_kc - min_kc + 1)?.reply()?;
        conn.flush()?;
        Ok(Self {
            conn,
            root,
            width,
            height,
            win,
            gc,
            mapped: false,
            per: km.keysyms_per_keycode as usize,
            keymap: km.keysyms,
            min_kc,
            look: Look::load(),
        })
    }

    pub fn monitors(&self) -> Vec<Monitor> {
        let m = self
            .conn
            .randr_get_monitors(self.root, true)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.monitors.iter().map(|m| Monitor { x: m.x as i32, y: m.y as i32, w: m.width as i32, h: m.height as i32 }).collect::<Vec<_>>())
            .unwrap_or_default();
        if m.is_empty() { vec![Monitor { x: 0, y: 0, w: self.width as i32, h: self.height as i32 }] } else { m }
    }

    /// Take the keyboard. i3 may still hold it for a moment after the key that started us.
    pub fn grab(&self) -> Res<()> {
        for _ in 0..100 {
            let r = self.conn.grab_keyboard(false, self.root, x11rb::CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC)?.reply()?;
            if r.status == GrabStatus::SUCCESS {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err("hop: could not grab the keyboard".into())
    }

    pub fn release(&mut self) {
        let _ = self.conn.ungrab_keyboard(x11rb::CURRENT_TIME);
        self.hide();
    }

    pub fn hide(&mut self) {
        if self.mapped {
            let _ = self.conn.unmap_window(self.win);
            self.mapped = false;
        }
        let _ = self.conn.flush();
    }

    pub fn next_key(&self) -> Res<Key> {
        loop {
            if let Input::Key(k) = self.next_input()? {
                return Ok(k);
            }
        }
    }

    pub fn next_input(&self) -> Res<Input> {
        loop {
            match self.conn.wait_for_event()? {
                Event::KeyPress(e) => {
                    let i = (e.detail.saturating_sub(self.min_kc)) as usize * self.per;
                    let sym = self.keymap.get(i).copied().unwrap_or(0);
                    let st = u16::from(e.state);
                    return Ok(Input::Key(Key { sym, shift: st & u16::from(KeyButMask::SHIFT) != 0, ctrl: st & u16::from(KeyButMask::CONTROL) != 0 }));
                }
                Event::ButtonPress(e) => return Ok(Input::Click { x: e.root_x as i32, y: e.root_y as i32 }),
                _ => {}
            }
        }
    }

    /// Cover the whole screen with one picture that also takes the mouse (Mission Control).
    pub fn show_full(&mut self, pm: Pixmap) -> Res<()> {
        self.conn.shape_mask(shape::SO::SET, shape::SK::BOUNDING, self.win, 0, 0, x11rb::NONE)?;
        self.conn.shape_mask(shape::SO::SET, shape::SK::INPUT, self.win, 0, 0, x11rb::NONE)?;
        if !self.mapped {
            self.conn.map_window(self.win)?;
            self.conn.configure_window(self.win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE))?;
            self.mapped = true;
        }
        self.put(0, 0, pm)?;
        self.conn.flush()?;
        Ok(())
    }

    fn put(&self, x: i16, y: i16, pm: Pixmap) -> Res<()> {
        let max = self.conn.maximum_request_bytes();
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        // premultiplied RGBA -> the server's BGRA
        let mut bgra = pm.take();
        for px in bgra.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
        }
        let rows = ((max.saturating_sub(64)) / (w * 4)).clamp(1, h);
        let mut r0 = 0;
        while r0 < h {
            let n = rows.min(h - r0);
            self.conn.put_image(ImageFormat::Z_PIXMAP, self.win, self.gc, w as u16, n as u16, x, y + r0 as i16, 0, 32, &bgra[r0 * w * 4..(r0 + n) * w * 4])?;
            r0 += n;
        }
        Ok(())
    }

    fn chip_box(&self, c: &Chip) -> (f32, f32, f32, f32) {
        let pad = c.size * 0.42;
        let lw = self.look.text_w(&c.label, c.size, false);
        let cap = (c.size * 0.5).max(11.0);
        let cw = c.caption.as_ref().map(|s| self.look.text_w(s, cap, true)).unwrap_or(0.0);
        let w = lw.max(cw) + pad * 2.0;
        let h = c.size * 1.3 + if c.caption.is_some() { cap * 1.5 } else { 0.0 };
        (c.cx - w / 2.0, c.cy - h / 2.0, w.ceil(), h.ceil())
    }

    fn render(&self, c: &Chip, w: f32, h: f32) -> Option<Pixmap> {
        let l = &self.look;
        let (sx, sy) = l.shadow.map(|(_, dx, dy)| (dx, dy)).unwrap_or((0.0, 0.0));
        let mut pm = Pixmap::new((w + sx) as u32 + 1, (h + sy) as u32 + 1)?;
        if let Some((sc, dx, dy)) = l.shadow {
            look::fill(&mut pm, dx, dy, w, h, l.radius, sc);
        }
        look::fill(&mut pm, 0.0, 0.0, w, h, l.radius, l.bg);
        look::stroke(&mut pm, 0.0, 0.0, w, h, l.radius, l.edge_w, l.edge);
        let lw = l.text_w(&c.label, c.size, false);
        let base = c.size * 0.15 + look::ascent(l, c.size, false);
        let mut x = (w - lw) / 2.0;
        for (i, ch) in c.label.chars().enumerate() {
            let col = if i < c.typed { l.dim } else { l.fg };
            x += look::text(&mut pm, l, &ch.to_string(), x, base, c.size, col, false);
        }
        if let Some(bar) = l.bar {
            look::fill(&mut pm, w / 2.0 - lw / 2.0, c.size * 1.22, lw, 2.0, 1.0, bar);
        }
        if let Some(cap) = &c.caption {
            let s = (c.size * 0.5).max(11.0);
            let cw = l.text_w(cap, s, true);
            look::text(&mut pm, l, cap, (w - cw) / 2.0, c.size * 1.3 + s * 1.1, s, l.fg.alpha(0.78), true);
        }
        Some(pm)
    }

    /// Show exactly these chips (an empty list hides the overlay).
    pub fn show(&mut self, chips: &[Chip]) -> Res<()> {
        if chips.is_empty() {
            self.hide();
            return Ok(());
        }
        let mut rects = Vec::with_capacity(chips.len());
        let mut imgs = Vec::with_capacity(chips.len());
        for c in chips {
            let (x, y, w, h) = self.chip_box(c);
            if let Some(pm) = self.render(c, w, h) {
                let (x, y) = (x.round() as i16, y.round() as i16);
                rects.push(Rectangle { x, y, width: pm.width() as u16, height: pm.height() as u16 });
                imgs.push((x, y, pm));
            }
        }
        self.conn.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::UNSORTED, self.win, 0, 0, &rects)?;
        self.conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, self.win, 0, 0, &[])?;
        if !self.mapped {
            self.conn.map_window(self.win)?;
            self.conn.configure_window(self.win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE))?;
            self.mapped = true;
        }
        for (x, y, pm) in imgs {
            self.put(x, y, pm)?;
        }
        self.conn.flush()?;
        Ok(())
    }

    pub fn pointer(&self) -> (i32, i32) {
        self.conn
            .query_pointer(self.root)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| (r.root_x as i32, r.root_y as i32))
            .unwrap_or((self.width as i32 / 2, self.height as i32 / 2))
    }

    pub fn warp(&self, x: i32, y: i32) {
        let x = x.clamp(0, self.width as i32 - 1) as i16;
        let y = y.clamp(0, self.height as i32 - 1) as i16;
        let _ = self.conn.warp_pointer(x11rb::NONE, self.root, 0, 0, 0, 0, x, y);
        let _ = self.conn.flush();
    }

    pub fn button(&self, b: u8, down: bool) {
        let t = if down { BUTTON_PRESS_EVENT } else { BUTTON_RELEASE_EVENT };
        let _ = self.conn.xtest_fake_input(t, b, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0);
        let _ = self.conn.flush();
    }

    pub fn click(&self, b: u8, times: u32) {
        for _ in 0..times {
            self.button(b, true);
            self.button(b, false);
        }
        let _ = self.conn.sync();
    }

    /// The colour on screen at (x, y), read from the root window with the overlay out of the way.
    pub fn sample(&mut self, x: i32, y: i32) -> Option<Rgba> {
        self.hide();
        let _ = self.conn.sync();
        let r = self.conn.get_image(ImageFormat::Z_PIXMAP, self.root, x as i16, y as i16, 1, 1, !0).ok()?.reply().ok()?;
        let d = r.data;
        (d.len() >= 3).then(|| Rgba(d[2] as f32 / 255.0, d[1] as f32 / 255.0, d[0] as f32 / 255.0, 1.0))
    }
}

#[derive(Default)]
pub struct GrabScratch {
    out: Vec<u32>,
    pub rgba: Vec<u8>,
}

/// Read the screen into `buf` at `scale` times smaller in small row strips (<= 32 rows)
/// so X11 replies stay small (~250 KB instead of ~8 MB) and glibc never holds huge arenas.
pub fn grab_screen_into(conn: &RustConnection, root: Window, w: u16, h: u16, scale: usize, buf: &mut GrabScratch) -> Option<(usize, usize)> {
    let max = conn.maximum_request_bytes();
    let rows = ((max.saturating_sub(64)) / (w as usize * 4)).clamp(1, 32).min(h as usize);
    let (ow, oh) = (w as usize / scale, h as usize / scale);
    buf.out.clear();
    buf.out.resize(ow * oh * 3, 0);
    let mut y0 = 0usize;
    while y0 < h as usize {
        let n = rows.min(h as usize - y0);
        let img = conn.get_image(ImageFormat::Z_PIXMAP, root, 0, y0 as i16, w, n as u16, !0).ok()?.reply().ok()?;
        let d = img.data;
        for yy in 0..n {
            let oy = (y0 + yy) / scale;
            if oy >= oh {
                continue;
            }
            let row = &d[yy * w as usize * 4..(yy + 1) * w as usize * 4];
            for ox in 0..ow {
                let o = (oy * ow + ox) * 3;
                for k in 0..scale {
                    let p = &row[(ox * scale + k) * 4..];
                    buf.out[o] += p[2] as u32;
                    buf.out[o + 1] += p[1] as u32;
                    buf.out[o + 2] += p[0] as u32;
                }
            }
        }
        y0 += n;
    }
    let div = (scale * scale) as u32;
    buf.rgba.clear();
    buf.rgba.reserve(ow * oh * 4);
    for px in buf.out.as_chunks::<3>().0 {
        buf.rgba.extend_from_slice(&[(px[0] / div) as u8, (px[1] / div) as u8, (px[2] / div) as u8, 255]);
    }
    Some((ow, oh))
}

/// The whole screen as straight RGBA, `scale` times smaller (box filter), or None on failure.
pub fn grab_screen(conn: &RustConnection, root: Window, w: u16, h: u16, scale: usize) -> Option<(usize, usize, Vec<u8>)> {
    let mut buf = GrabScratch::default();
    let (ow, oh) = grab_screen_into(conn, root, w, h, scale, &mut buf)?;
    Some((ow, oh, buf.rgba))
}
