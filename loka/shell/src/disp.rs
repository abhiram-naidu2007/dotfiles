//! The display, X11 (i3) or Wayland (niri), behind one set of calls.
//! Wayland when LOKA_BACKEND=wayland, or niri's socket is set, or a Wayland session says so;
//! X11 otherwise (LOKA_BACKEND=x11 forces it).

use std::error::Error;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::time::Instant;

use tiny_skia::Pixmap;

use crate::canvas::IRect;
use crate::{wl, x11};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// What happened on a surface; the u32 is the surface's id. Coordinates are surface-relative.
#[derive(Debug)]
pub enum Ev {
    Expose(u32),
    Motion(u32, f32, f32),
    Leave(u32),
    /// Button as on X11: 1 left, 2 middle, 3 right, 4 and 5 wheel up and down.
    Press(u32, f32, f32, u8),
    /// Release: surface and x (all the island needs).
    Release(u32, f32),
    /// Keysym and X11-style modifier bits (1 Shift, 2 Lock, 4 Control).
    Key(u32, u16),
    /// The screen has a new size.
    Screen(u16, u16),
    /// Something new is on the clipboard, offered as these types (empty on X11: ask xclip).
    Clipboard(Vec<String>),
    Other,
}

pub struct Surface {
    pub id: u32,
    pub width: u16,
    pub height: u16,
    pub pixmap: Pixmap,
    shm: Option<x11::Shm>,
}

pub enum Display {
    X(Box<x11::Display>),
    W(Box<wl::Display>),
}

pub fn wayland_wanted() -> bool {
    match std::env::var("LOKA_BACKEND").as_deref() {
        Ok("x11") => return false,
        Ok("wayland") => return true,
        _ => {}
    }
    let set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    set("NIRI_SOCKET") || (set("WAYLAND_DISPLAY") && std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland"))
}

impl Display {
    pub fn connect() -> Result<Self> {
        if wayland_wanted() {
            Ok(Display::W(Box::new(wl::Display::connect()?)))
        } else {
            Ok(Display::X(Box::new(x11::Display::connect()?)))
        }
    }

    pub fn is_wayland(&self) -> bool {
        matches!(self, Display::W(_))
    }

    pub fn screen_size(&self) -> (u16, u16) {
        match self {
            Display::X(d) => d.screen_size(),
            Display::W(d) => d.screen_size(),
        }
    }

    pub fn create_surface(&mut self, x: i16, y: i16, width: u16, height: u16, class: &str) -> Result<Surface> {
        let pixmap = Pixmap::new(width as u32, height as u32).ok_or("bad surface size")?;
        match self {
            Display::X(d) => {
                let (id, shm) = d.create_surface(x, y, width, height, class)?;
                Ok(Surface { id, width, height, pixmap, shm: Some(shm) })
            }
            Display::W(d) => {
                let id = d.create_surface(x, y, width, height, class)?;
                Ok(Surface { id, width, height, pixmap, shm: None })
            }
        }
    }

    pub fn set_input_region(&mut self, s: &Surface, rects: &[IRect]) -> Result<()> {
        match self {
            Display::X(d) => d.set_input_region(s.id, rects),
            Display::W(d) => {
                d.set_input_region(s.id, rects);
                Ok(())
            }
        }
    }

    pub fn present(&mut self, s: &mut Surface, damage: IRect) -> Result<()> {
        match (self, &s.shm) {
            (Display::X(d), Some(shm)) => d.present(s.id, shm, s.width, s.height, &s.pixmap, damage),
            (Display::W(d), _) => d.present(s.id, &s.pixmap, damage),
            _ => Ok(()),
        }
    }

    /// Before polling; true when events are waiting already.
    pub fn prepare(&mut self) -> Result<bool> {
        match self {
            Display::X(_) => Ok(false),
            Display::W(d) => d.prepare(),
        }
    }

    pub fn fd(&self) -> BorrowedFd<'_> {
        match self {
            Display::X(d) => std::os::fd::AsFd::as_fd(d.conn.stream()),
            Display::W(d) => d.fd(),
        }
    }

    pub fn after_poll(&mut self, readable: bool) -> Result<()> {
        match self {
            Display::X(_) => Ok(()),
            Display::W(d) => d.after_poll(readable),
        }
    }

    pub fn flush(&mut self) -> Result<()> {
        match self {
            Display::X(d) => {
                x11rb::connection::Connection::flush(&d.conn)?;
                Ok(())
            }
            Display::W(d) => d.flush(),
        }
    }

    /// When the backend needs the loop awake (Wayland key repeat).
    pub fn wake(&self) -> Option<Instant> {
        match self {
            Display::X(_) => None,
            Display::W(d) => d.wake(),
        }
    }

    pub fn next_event(&mut self) -> Result<Option<Ev>> {
        match self {
            Display::X(d) => d.next_event(),
            Display::W(d) => Ok(d.next_event()),
        }
    }

    pub fn grab_keyboard(&mut self, s: &Surface) -> bool {
        match self {
            Display::X(d) => d.grab_keyboard(s.id),
            Display::W(d) => d.grab_keyboard(s.id),
        }
    }

    pub fn ungrab_keyboard(&mut self) {
        match self {
            Display::X(d) => d.ungrab_keyboard(),
            Display::W(d) => d.ungrab_keyboard(),
        }
    }

    pub fn grab_pointer(&mut self, s: &Surface) -> bool {
        match self {
            Display::X(d) => d.grab_pointer(s.id),
            Display::W(d) => d.grab_pointer(s.id),
        }
    }

    pub fn ungrab_pointer(&mut self) {
        match self {
            Display::X(d) => d.ungrab_pointer(),
            Display::W(d) => d.ungrab_pointer(),
        }
    }

    pub fn watch_clipboard(&self, s: &Surface) -> Result<()> {
        match self {
            Display::X(d) => d.watch_clipboard(s.id),
            Display::W(_) => Ok(()),
        }
    }

    pub fn watch_screen(&self) -> Result<()> {
        match self {
            Display::X(d) => d.watch_screen(),
            Display::W(_) => Ok(()),
        }
    }

    pub fn destroy(&mut self, s: Surface) {
        match (self, s.shm) {
            (Display::X(d), Some(shm)) => d.destroy(s.id, shm),
            (Display::W(d), _) => d.destroy(s.id),
            _ => {}
        }
    }

    pub fn move_window(&mut self, s: &Surface, x: i16, y: i16) {
        match self {
            Display::X(d) => d.move_window(s.id, x, y),
            Display::W(d) => d.move_window(s.id, x, y),
        }
    }

    /// Night light at strength `s` of the `k` kelvin tint (X11: RandR on its own thread).
    pub fn night_light(&mut self, s: f32, k: u32) {
        match self {
            Display::X(_) => crate::gamma::apply(s, k),
            Display::W(d) => {
                if let Some(key) = crate::gamma::changed(s) {
                    d.set_gamma((key > 0.0).then(|| crate::gamma::gains(key, k)));
                }
            }
        }
    }

    pub fn set_inhibit(&mut self, surf_id: u32, on: bool) {
        if let Display::W(d) = self {
            d.set_inhibit(surf_id, on);
        }
    }

    /// Wayland: ask for the clipboard as `mime`; the data comes through the returned pipe.
    pub fn receive_clip(&mut self, mime: &str) -> Option<OwnedFd> {
        match self {
            Display::X(_) => None,
            Display::W(d) => d.receive_clip(mime),
        }
    }

    /// Wayland: put `data` on the clipboard as each of `mimes`.
    pub fn set_clipboard(&mut self, mimes: &[&str], data: Vec<u8>) {
        if let Display::W(d) = self {
            d.set_clipboard(mimes, data);
        }
    }
}
