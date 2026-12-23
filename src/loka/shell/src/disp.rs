//! The display: niri's Wayland, through wl.rs, behind the calls the app makes.

use std::error::Error;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::time::Instant;

use tiny_skia::Pixmap;

use crate::canvas::IRect;
use crate::wl;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// What happened on a surface; the u32 is the surface's id. Coordinates are surface-relative.
pub const HELD: u16 = 0x8000;

#[derive(Debug)]
pub enum Ev {
    Expose(u32),
    Motion(u32, f32, f32),
    Leave(u32),
    /// Button: 1 left, 2 middle, 3 right, 4 and 5 wheel up and down (the X11 numbers).
    Press(u32, f32, f32, u8),
    /// Release: surface and x (all the island needs).
    Release(u32, f32),
    /// Keysym and modifier bits (1 Shift, 2 Lock, 4 Control, HELD for a repeat).
    Key(u32, u16),
    Screens,
    /// Something new is on the clipboard, offered as these types.
    Clipboard(Vec<String>),
}

pub struct Surface {
    pub id: u32,
    pub width: u16,
    pub height: u16,
    pub pixmap: Pixmap,
}

pub struct Display(Box<wl::Display>);

impl Display {
    pub fn connect() -> Result<Self> {
        Ok(Display(Box::new(wl::Display::connect()?)))
    }

    pub fn screen_size(&self) -> (u16, u16) {
        self.0.screen_size()
    }

    pub fn screens(&self) -> Vec<(String, u16, u16)> {
        self.0.screens()
    }

    pub fn alive(&self, s: &Surface) -> bool {
        self.0.alive(s.id)
    }

    pub fn create_surface(&mut self, x: i16, y: i16, width: u16, height: u16, class: &str) -> Result<Surface> {
        self.create_surface_on(x, y, width, height, class, None)
    }

    pub fn create_surface_on(&mut self, x: i16, y: i16, width: u16, height: u16, class: &str, screen: Option<&str>) -> Result<Surface> {
        let pixmap = Pixmap::new(width as u32, height as u32).ok_or("bad surface size")?;
        let id = self.0.create_surface(x, y, width, height, class, screen)?;
        Ok(Surface { id, width, height, pixmap })
    }

    pub fn set_input_region(&mut self, s: &Surface, rects: &[IRect]) -> Result<()> {
        self.0.set_input_region(s.id, rects);
        Ok(())
    }

    pub fn present(&mut self, s: &mut Surface, damage: IRect) -> Result<()> {
        self.0.present(s.id, &s.pixmap, damage)
    }

    /// Before polling; true when events are waiting already.
    pub fn prepare(&mut self) -> Result<bool> {
        self.0.prepare()
    }

    pub fn fd(&self) -> BorrowedFd<'_> {
        self.0.fd()
    }

    pub fn after_poll(&mut self, readable: bool) -> Result<()> {
        self.0.after_poll(readable)
    }

    pub fn flush(&mut self) -> Result<()> {
        self.0.flush()
    }

    /// When the display needs the loop awake (key repeat).
    pub fn wake(&self) -> Option<Instant> {
        self.0.wake()
    }

    pub fn next_event(&mut self) -> Result<Option<Ev>> {
        Ok(self.0.next_event())
    }

    pub fn grab_keyboard(&mut self, s: &Surface) -> bool {
        self.0.grab_keyboard(s.id)
    }

    pub fn ungrab_keyboard(&mut self) {
        self.0.ungrab_keyboard()
    }

    pub fn grab_pointer(&mut self, s: &Surface) -> bool {
        self.0.grab_pointer(s.id)
    }

    pub fn ungrab_pointer(&mut self) {
        self.0.ungrab_pointer()
    }

    pub fn destroy(&mut self, s: Surface) {
        self.0.destroy(s.id)
    }

    pub fn move_window(&mut self, s: &Surface, x: i16, y: i16) {
        self.0.move_window(s.id, x, y)
    }

    /// Night light at strength `s` of the `k` kelvin tint.
    pub fn night_light(&mut self, s: f32, k: u32) {
        if let Some(key) = crate::gamma::changed(s) {
            self.0.set_gamma((key > 0.0).then(|| crate::gamma::gains(key, k)));
        }
    }

    pub fn set_inhibit(&mut self, surf_id: u32, on: bool) {
        self.0.set_inhibit(surf_id, on);
    }

    /// Ask for the clipboard as `mime`; the data comes through the returned pipe.
    pub fn receive_clip(&mut self, mime: &str) -> Option<OwnedFd> {
        self.0.receive_clip(mime)
    }

    /// Put `data` on the clipboard as each of `mimes`.
    pub fn set_clipboard(&mut self, mimes: &[&str], data: Vec<u8>) {
        self.0.set_clipboard(mimes, data);
    }
}
