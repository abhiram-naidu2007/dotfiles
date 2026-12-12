//! The Wayland backend, for niri (any compositor with wlr-layer-shell works): the same calls as
//! x11.rs. Surfaces are layer-shell surfaces drawn through wl_shm. The keyboard goes to a surface
//! through keyboard_interactivity instead of a grab. While the island or a menu is open, a
//! transparent "catcher" surface takes the clicks that land outside loka, as the X11 pointer grab
//! does. The clipboard history reads ext (or wlr) data-control, and the night light sets
//! wlr-gamma-control ramps.

use std::collections::{HashMap, VecDeque};
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::raw::RawPool;
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{
    delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_seat, delegate_shm,
    registry_handlers,
};
use tiny_skia::Pixmap;
use wayland_client::backend::{ObjectId, ReadEventsGuard};
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{wl_buffer, wl_keyboard, wl_output, wl_pointer, wl_region, wl_seat, wl_shm, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, event_created_child};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1 as ext_dev, ext_data_control_manager_v1 as ext_mgr, ext_data_control_offer_v1 as ext_off,
    ext_data_control_source_v1 as ext_src,
};
use wayland_protocols::wp::cursor_shape::v1::client::{wp_cursor_shape_device_v1 as cursor_dev, wp_cursor_shape_manager_v1 as cursor_mgr};
use wayland_protocols::wp::idle_inhibit::zv1::client::{zwp_idle_inhibit_manager_v1 as idle_mgr, zwp_idle_inhibitor_v1 as idle_inh};
use wayland_protocols::wp::viewporter::client::{wp_viewport, wp_viewporter};
use wayland_protocols_wlr::data_control::v1::client::{
    zwlr_data_control_device_v1 as wlr_dev, zwlr_data_control_manager_v1 as wlr_mgr, zwlr_data_control_offer_v1 as wlr_off,
    zwlr_data_control_source_v1 as wlr_src,
};
use wayland_protocols_wlr::gamma_control::v1::client::{zwlr_gamma_control_manager_v1 as gamma_mgr, zwlr_gamma_control_v1 as gamma_ctl};

use crate::canvas::IRect;
use crate::disp::{Ev, Result};

fn union(a: IRect, b: IRect) -> IRect {
    let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
    let (x1, y1) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    IRect::new(x0, y0, x1 - x0, y1 - y0)
}

/// Buffers per surface at most: one on screen, one being drawn, spares while niri holds them.
const MAX_BUFS: usize = 4;

struct BufData {
    id: u32,
    busy: AtomicBool,
}

struct Buf {
    wl: wl_buffer::WlBuffer,
    data: Arc<BufData>,
    /// Part of this buffer that is older than the pixmap.
    stale: Option<IRect>,
}

struct Surf {
    layer: LayerSurface,
    pos: (i32, i32),
    size: (u32, u32),
    configured: bool,
    pool: Option<RawPool>,
    bufs: Vec<Buf>,
    /// Last input region; None is the whole surface.
    input: Option<Vec<IRect>>,
    /// A frame was dropped (no free buffer, or not configured yet): ask for a redraw.
    lost: bool,
    /// The catcher: clicks on it go to this surface.
    catch_for: Option<u32>,
    viewport: Option<wp_viewport::WpViewport>,
}

/// The keymap and state of the keyboard, through libxkbcommon loaded at run time.
struct Xkb {
    ctx: *mut xkbcommon_dl::xkb_context,
    keymap: *mut xkbcommon_dl::xkb_keymap,
    state: *mut xkbcommon_dl::xkb_state,
}

impl Xkb {
    fn new(fd: OwnedFd, size: u32) -> Option<Self> {
        use xkbcommon_dl::*;
        let h = xkbcommon_option()?;
        let len = size as usize;
        let map = unsafe {
            rustix::mm::mmap(std::ptr::null_mut(), len, rustix::mm::ProtFlags::READ, rustix::mm::MapFlags::PRIVATE, &fd, 0).ok()?
        };
        unsafe {
            let ctx = (h.xkb_context_new)(xkb_context_flags::XKB_CONTEXT_NO_FLAGS);
            let keymap = if ctx.is_null() {
                std::ptr::null_mut()
            } else {
                (h.xkb_keymap_new_from_string)(
                    ctx,
                    map as *const _,
                    xkb_keymap_format::XKB_KEYMAP_FORMAT_TEXT_V1,
                    xkb_keymap_compile_flags::XKB_KEYMAP_COMPILE_NO_FLAGS,
                )
            };
            let _ = rustix::mm::munmap(map, len);
            if keymap.is_null() {
                if !ctx.is_null() {
                    (h.xkb_context_unref)(ctx);
                }
                return None;
            }
            let state = (h.xkb_state_new)(keymap);
            if state.is_null() {
                (h.xkb_keymap_unref)(keymap);
                (h.xkb_context_unref)(ctx);
                return None;
            }
            Some(Self { ctx, keymap, state })
        }
    }

    fn sym(&self, key: u32) -> u32 {
        let h = xkbcommon_dl::xkbcommon_handle();
        unsafe { (h.xkb_state_key_get_one_sym)(self.state, key + 8) }
    }

    fn repeats(&self, key: u32) -> bool {
        let h = xkbcommon_dl::xkbcommon_handle();
        unsafe { (h.xkb_keymap_key_repeats)(self.keymap, key + 8) != 0 }
    }

    /// Update the modifiers; returns X11-style state bits (1 Shift, 2 Lock, 4 Control).
    fn mods(&self, depressed: u32, latched: u32, locked: u32, group: u32) -> u16 {
        use xkbcommon_dl::xkb_state_component;
        let h = xkbcommon_dl::xkbcommon_handle();
        let on = |name: &[u8]| unsafe {
            (h.xkb_state_mod_name_is_active)(self.state, name.as_ptr() as *const _, xkb_state_component::XKB_STATE_MODS_EFFECTIVE) > 0
        };
        unsafe {
            (h.xkb_state_update_mask)(self.state, depressed, latched, locked, 0, 0, group);
        }
        (on(b"Shift\0") as u16) | (on(b"Lock\0") as u16) << 1 | (on(b"Control\0") as u16) << 2
    }
}

impl Drop for Xkb {
    fn drop(&mut self) {
        let h = xkbcommon_dl::xkbcommon_handle();
        unsafe {
            (h.xkb_state_unref)(self.state);
            (h.xkb_keymap_unref)(self.keymap);
            (h.xkb_context_unref)(self.ctx);
        }
    }
}

enum ClipDev {
    Ext(ext_mgr::ExtDataControlManagerV1, ext_dev::ExtDataControlDeviceV1),
    Wlr(wlr_mgr::ZwlrDataControlManagerV1, wlr_dev::ZwlrDataControlDeviceV1),
}

enum Offer {
    Ext(ext_off::ExtDataControlOfferV1),
    Wlr(wlr_off::ZwlrDataControlOfferV1),
}

impl Offer {
    fn receive(&self, mime: &str, fd: BorrowedFd) {
        match self {
            Offer::Ext(o) => o.receive(mime.to_owned(), fd),
            Offer::Wlr(o) => o.receive(mime.to_owned(), fd),
        }
    }

    fn destroy(&self) {
        match self {
            Offer::Ext(o) => o.destroy(),
            Offer::Wlr(o) => o.destroy(),
        }
    }
}

enum Source {
    Ext(ext_src::ExtDataControlSourceV1),
    Wlr(wlr_src::ZwlrDataControlSourceV1),
}

impl Source {
    fn id(&self) -> ObjectId {
        match self {
            Source::Ext(s) => s.id(),
            Source::Wlr(s) => s.id(),
        }
    }
}

struct Gamma {
    output: wl_output::WlOutput,
    ctl: gamma_ctl::ZwlrGammaControlV1,
    size: u32,
}

struct State {
    registry: RegistryState,
    outputs: OutputState,
    seats: SeatState,
    compositor: CompositorState,
    shm: Shm,
    layers: LayerShell,
    viewporter: Option<wp_viewporter::WpViewporter>,
    cursor_mgr: Option<cursor_mgr::WpCursorShapeManagerV1>,
    idle_mgr: Option<idle_mgr::ZwpIdleInhibitManagerV1>,
    idle_inh: Option<idle_inh::ZwpIdleInhibitorV1>,
    gamma_mgr: Option<gamma_mgr::ZwlrGammaControlManagerV1>,
    ext_dc: Option<ext_mgr::ExtDataControlManagerV1>,
    wlr_dc: Option<wlr_mgr::ZwlrDataControlManagerV1>,

    next_id: u32,
    surfs: HashMap<u32, Surf>,
    by_obj: HashMap<ObjectId, u32>,
    events: VecDeque<Ev>,
    size: (u16, u16),

    pointer: Option<wl_pointer::WlPointer>,
    cursor: Option<cursor_dev::WpCursorShapeDeviceV1>,
    under: Option<u32>,
    at: (f64, f64),
    scroll: (f64, f64),

    keyboard: Option<wl_keyboard::WlKeyboard>,
    xkb: Option<Xkb>,
    mods: u16,
    /// Keys per second and delay in ms, from the compositor.
    rate: (i32, i32),
    repeat: Option<(u32, Instant)>,
    kb_grab: Option<u32>,
    catcher: Option<u32>,

    clip: Option<ClipDev>,
    sel: Option<Offer>,
    sources: Vec<Source>,

    gammas: Vec<Gamma>,
    gains: Option<(f32, f32, f32)>,
}

pub struct Display {
    conn: Connection,
    queue: EventQueue<State>,
    qh: QueueHandle<State>,
    st: State,
    guard: Option<ReadEventsGuard>,
}

impl State {
    fn id_of(&self, s: &wl_surface::WlSurface) -> Option<u32> {
        self.by_obj.get(&s.id()).copied()
    }

    fn output_size(&self) -> Option<(u16, u16)> {
        let o = self.outputs.outputs().next()?;
        let info = self.outputs.info(&o)?;
        let (w, h) = info.logical_size.or_else(|| info.modes.iter().find(|m| m.current).map(|m| m.dimensions))?;
        (w > 0 && h > 0).then_some((w as u16, h as u16))
    }

    /// Where pointer input on `id` goes: clicks on the catcher go to the surface it guards.
    fn route(&self, id: u32) -> (u32, f32, f32) {
        let (x, y) = (self.at.0 as f32, self.at.1 as f32);
        match self.surfs.get(&id).and_then(|s| s.catch_for) {
            Some(t) => {
                let (tx, ty) = self.surfs.get(&t).map(|s| s.pos).unwrap_or((0, 0));
                (t, x - tx as f32, y - ty as f32)
            }
            None => (id, x, y),
        }
    }

    /// The catcher covers the screen except loka's own surfaces, whose clicks stay theirs
    /// (as X11's owner_events).
    fn catcher_region(&mut self, qh: &QueueHandle<Self>) {
        let Some(cid) = self.catcher else { return };
        let Some(c) = self.surfs.get(&cid) else { return };
        if !c.configured {
            return;
        }
        let r = self.compositor.wl_compositor().create_region(qh, ());
        r.add(0, 0, c.size.0 as i32, c.size.1 as i32);
        for (id, s) in &self.surfs {
            if *id == cid {
                continue;
            }
            match &s.input {
                Some(rects) => {
                    for q in rects {
                        r.subtract(s.pos.0 + q.x, s.pos.1 + q.y, q.w, q.h);
                    }
                }
                None => r.subtract(s.pos.0, s.pos.1, s.size.0 as i32, s.size.1 as i32),
            }
        }
        let wl = c.layer.wl_surface();
        wl.set_input_region(Some(&r));
        wl.commit();
        r.destroy();
    }

    /// The catcher's content: one transparent pixel, stretched by the viewporter.
    fn catcher_buffer(&mut self, id: u32, qh: &QueueHandle<Self>) {
        let vp = self.viewporter.clone();
        let Some(s) = self.surfs.get_mut(&id) else { return };
        let (w, h) = if vp.is_some() { (1, 1) } else { (s.size.0.max(1), s.size.1.max(1)) };
        if s.bufs.is_empty() {
            let len = (w * h * 4) as usize;
            let Ok(mut pool) = RawPool::new(len, &self.shm) else { return };
            pool.mmap()[..len].fill(0);
            let data = Arc::new(BufData { id, busy: AtomicBool::new(false) });
            let wl = pool.create_buffer(0, w as i32, h as i32, w as i32 * 4, wl_shm::Format::Argb8888, data.clone(), qh);
            s.bufs.push(Buf { wl, data, stale: None });
            s.pool = Some(pool);
        }
        let wl = s.layer.wl_surface().clone();
        if let Some(vp) = vp {
            let v = s.viewport.get_or_insert_with(|| vp.get_viewport(&wl, qh, ()));
            v.set_destination(s.size.0.max(1) as i32, s.size.1.max(1) as i32);
        }
        wl.attach(Some(&s.bufs[0].wl), 0, 0);
        wl.damage_buffer(0, 0, w as i32, h as i32);
        wl.commit();
    }

    fn tick_repeat(&mut self, now: Instant) {
        let Some((key, at)) = self.repeat else { return };
        if now < at || self.rate.0 <= 0 {
            return;
        }
        if let Some(x) = &self.xkb {
            self.events.push_back(Ev::Key(x.sym(key), self.mods));
        }
        let every = Duration::from_micros(1_000_000 / self.rate.0 as u64);
        self.repeat = Some((key, (at + every).max(now)));
    }

    fn gamma_apply(&self, g: &Gamma) {
        let Some((r, gr, b)) = self.gains else { return };
        if g.size < 2 {
            return;
        }
        let n = g.size as usize;
        let mut bytes = Vec::with_capacity(n * 6);
        for gain in [r, gr, b] {
            for v in crate::gamma::ramp(n, gain) {
                bytes.extend_from_slice(&v.to_ne_bytes());
            }
        }
        let Ok(fd) = rustix::fs::memfd_create("loka-gamma", rustix::fs::MemfdFlags::CLOEXEC) else { return };
        let mut f = std::fs::File::from(fd);
        if f.write_all(&bytes).is_ok() && f.rewind().is_ok() {
            g.ctl.set_gamma(f.as_fd());
        }
    }

    fn gamma_attach(&mut self, qh: &QueueHandle<Self>) {
        let Some(m) = self.gamma_mgr.clone() else { return };
        for o in self.outputs.outputs() {
            if !self.gammas.iter().any(|g| g.output == o) {
                let ctl = m.get_gamma_control(&o, qh, ());
                self.gammas.push(Gamma { output: o, ctl, size: 0 });
            }
        }
    }

    fn clip_attach(&mut self, qh: &QueueHandle<Self>) {
        if self.clip.is_some() {
            return;
        }
        let Some(seat) = self.seats.seats().next() else { return };
        if let Some(m) = self.ext_dc.clone() {
            let d = m.get_data_device(&seat, qh, ());
            self.clip = Some(ClipDev::Ext(m, d));
        } else if let Some(m) = self.wlr_dc.clone() {
            let d = m.get_data_device(&seat, qh, ());
            self.clip = Some(ClipDev::Wlr(m, d));
        }
    }

    fn selection(&mut self, offer: Option<Offer>, mimes: Vec<String>) {
        if let Some(old) = self.sel.take() {
            old.destroy();
        }
        if let Some(o) = offer {
            self.sel = Some(o);
            self.events.push_back(Ev::Clipboard(mimes));
        }
    }
}

impl Display {
    pub fn connect() -> Result<Self> {
        let conn = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<State>(&conn)?;
        let qh = queue.handle();
        let compositor = CompositorState::bind(&globals, &qh)?;
        let layers = LayerShell::bind(&globals, &qh).map_err(|_| "the compositor lacks wlr-layer-shell")?;
        let shm = Shm::bind(&globals, &qh)?;
        let st = State {
            registry: RegistryState::new(&globals),
            outputs: OutputState::new(&globals, &qh),
            seats: SeatState::new(&globals, &qh),
            compositor,
            shm,
            layers,
            viewporter: globals.bind(&qh, 1..=1, ()).ok(),
            cursor_mgr: globals.bind(&qh, 1..=1, ()).ok(),
            idle_mgr: globals.bind(&qh, 1..=1, ()).ok(),
            idle_inh: None,
            gamma_mgr: globals.bind(&qh, 1..=1, ()).ok(),
            ext_dc: globals.bind(&qh, 1..=1, ()).ok(),
            wlr_dc: globals.bind(&qh, 1..=2, ()).ok(),
            next_id: 1,
            surfs: HashMap::new(),
            by_obj: HashMap::new(),
            events: VecDeque::new(),
            size: (0, 0),
            pointer: None,
            cursor: None,
            under: None,
            at: (0.0, 0.0),
            scroll: (0.0, 0.0),
            keyboard: None,
            xkb: None,
            mods: 0,
            rate: (25, 600),
            repeat: None,
            kb_grab: None,
            catcher: None,
            clip: None,
            sel: None,
            sources: Vec::new(),
            gammas: Vec::new(),
            gains: None,
        };
        let mut d = Self { conn, queue, qh, st, guard: None };
        d.queue.roundtrip(&mut d.st)?;
        d.st.clip_attach(&d.qh);
        d.queue.roundtrip(&mut d.st)?;
        d.st.size = d.st.output_size().unwrap_or((1920, 1080));
        // events from the first roundtrips (a selection made before loka started) are not news
        d.st.events.clear();
        Ok(d)
    }

    pub fn screen_size(&self) -> (u16, u16) {
        self.st.size
    }

    pub fn create_surface(&mut self, x: i16, y: i16, width: u16, height: u16, class: &str) -> Result<u32> {
        let id = self.make(x as i32, y as i32, width as u32, height as u32, class, None);
        for _ in 0..4 {
            if self.st.surfs.get(&id).is_none_or(|s| s.configured) {
                break;
            }
            self.queue.roundtrip(&mut self.st)?;
        }
        Ok(id)
    }

    fn make(&mut self, x: i32, y: i32, w: u32, h: u32, class: &str, catch_for: Option<u32>) -> u32 {
        let st = &mut self.st;
        let wl = st.compositor.create_surface(&self.qh);
        let (layer, anchor, zone) = match class {
            // the bar: along the top edge, windows start below it
            "loka" => (Layer::Top, Anchor::TOP | Anchor::LEFT | Anchor::RIGHT, h as i32),
            "loka-walls" => (Layer::Overlay, Anchor::all(), -1),
            "loka-catcher" => (Layer::Top, Anchor::all(), -1),
            // island and menus: placed by their margins, over the bar, ignoring its zone
            _ => (Layer::Overlay, Anchor::TOP | Anchor::LEFT, -1),
        };
        let ls = st.layers.create_layer_surface(&self.qh, wl.clone(), layer, Some(class.to_owned()), None);
        ls.set_anchor(anchor);
        ls.set_exclusive_zone(zone);
        ls.set_keyboard_interactivity(KeyboardInteractivity::None);
        if anchor == Anchor::TOP | Anchor::LEFT {
            ls.set_margin(y, 0, 0, x);
        }
        if catch_for.is_some() {
            ls.set_size(0, 0);
        } else {
            ls.set_size(w, h);
        }
        ls.commit();
        let id = st.next_id;
        st.next_id += 1;
        st.by_obj.insert(wl.id(), id);
        st.surfs.insert(
            id,
            Surf {
                layer: ls,
                pos: if anchor.contains(Anchor::LEFT | Anchor::RIGHT) { (0, 0) } else { (x, y) },
                size: (w, h),
                configured: false,
                pool: None,
                bufs: Vec::new(),
                input: None,
                lost: false,
                catch_for,
                viewport: None,
            },
        );
        id
    }

    pub fn set_input_region(&mut self, id: u32, rects: &[IRect]) {
        let st = &mut self.st;
        let Some(s) = st.surfs.get_mut(&id) else { return };
        if s.input.as_deref() == Some(rects) {
            return;
        }
        s.input = Some(rects.to_vec());
        let r = st.compositor.wl_compositor().create_region(&self.qh, ());
        for q in rects {
            r.add(q.x, q.y, q.w, q.h);
        }
        let wl = s.layer.wl_surface();
        wl.set_input_region(Some(&r));
        wl.commit();
        r.destroy();
        st.catcher_region(&self.qh);
    }

    pub fn present(&mut self, id: u32, pm: &Pixmap, damage: IRect) -> Result<()> {
        let st = &mut self.st;
        let Some(s) = st.surfs.get_mut(&id) else { return Ok(()) };
        let (w, h) = (pm.width(), pm.height());
        let d = damage.clip(w as i32, h as i32);
        if d.w <= 0 || d.h <= 0 {
            return Ok(());
        }
        if !s.configured {
            s.lost = true;
            return Ok(());
        }
        let len = (w * h * 4) as usize;
        let full = IRect::new(0, 0, w as i32, h as i32);
        let i = match s.bufs.iter().position(|b| !b.data.busy.load(Ordering::Acquire)) {
            Some(i) => i,
            None if s.bufs.len() < MAX_BUFS => {
                let n = s.bufs.len();
                if s.pool.is_none() {
                    s.pool = Some(RawPool::new(len * 2, &st.shm)?);
                }
                let pool = s.pool.as_mut().ok_or("no pool")?;
                if pool.len() < (n + 1) * len {
                    pool.resize((n + 1) * len)?;
                }
                let data = Arc::new(BufData { id, busy: AtomicBool::new(false) });
                let wl = pool.create_buffer((n * len) as i32, w as i32, h as i32, w as i32 * 4, wl_shm::Format::Argb8888, data.clone(), &self.qh);
                s.bufs.push(Buf { wl, data, stale: Some(full) });
                n
            }
            None => {
                s.lost = true;
                return Ok(());
            }
        };
        let r = s.bufs[i].stale.take().map_or(d, |st| union(st, d)).clip(w as i32, h as i32);
        let Some(pool) = s.pool.as_mut() else { return Ok(()) };
        let dst = &mut pool.mmap()[i * len..(i + 1) * len];
        let src = pm.data();
        let stride = w as usize * 4;
        for row in r.y as usize..(r.y + r.h) as usize {
            let a = row * stride + r.x as usize * 4;
            let b = a + r.w as usize * 4;
            for (o, p) in dst[a..b].as_chunks_mut::<4>().0.iter_mut().zip(src[a..b].as_chunks::<4>().0.iter()) {
                o[0] = p[2];
                o[1] = p[1];
                o[2] = p[0];
                o[3] = p[3];
            }
        }
        for (j, b) in s.bufs.iter_mut().enumerate() {
            if j != i {
                b.stale = Some(b.stale.map_or(d, |st| union(st, d)));
            }
        }
        s.bufs[i].data.busy.store(true, Ordering::Release);
        let wl = s.layer.wl_surface();
        wl.attach(Some(&s.bufs[i].wl), 0, 0);
        // all that was rewritten in this buffer, not only this frame's change: niri keeps a
        // texture per buffer and uploads just the damaged part of it
        wl.damage_buffer(r.x, r.y, r.w, r.h);
        wl.commit();
        Ok(())
    }

    /// Before polling: dispatch what is queued, flush, and take the read lock.
    /// True when events wait already, so the poll must not sleep.
    pub fn prepare(&mut self) -> Result<bool> {
        loop {
            self.queue.dispatch_pending(&mut self.st)?;
            self.queue.flush()?;
            if let Some(g) = self.queue.prepare_read() {
                self.guard = Some(g);
                break;
            }
        }
        Ok(!self.st.events.is_empty())
    }

    pub fn fd(&self) -> BorrowedFd<'_> {
        match &self.guard {
            Some(g) => g.connection_fd(),
            None => self.conn.as_fd(),
        }
    }

    pub fn after_poll(&mut self, readable: bool) -> Result<()> {
        if let Some(g) = self.guard.take()
            && readable
        {
            match g.read() {
                Ok(_) => {}
                Err(wayland_client::backend::WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
        }
        self.queue.dispatch_pending(&mut self.st)?;
        Ok(())
    }

    pub fn flush(&mut self) -> Result<()> {
        self.queue.flush()?;
        Ok(())
    }

    /// When key repeat needs the loop to wake.
    pub fn wake(&self) -> Option<Instant> {
        self.st.repeat.map(|r| r.1)
    }

    pub fn next_event(&mut self) -> Option<Ev> {
        self.st.tick_repeat(Instant::now());
        self.st.events.pop_front()
    }

    pub fn grab_keyboard(&mut self, id: u32) -> bool {
        if self.st.kb_grab == Some(id) {
            return true;
        }
        self.ungrab_keyboard();
        let Some(s) = self.st.surfs.get(&id) else { return false };
        s.layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        s.layer.commit();
        self.st.kb_grab = Some(id);
        true
    }

    pub fn ungrab_keyboard(&mut self) {
        if let Some(id) = self.st.kb_grab.take()
            && let Some(s) = self.st.surfs.get(&id)
        {
            s.layer.set_keyboard_interactivity(KeyboardInteractivity::None);
            s.layer.commit();
        }
        self.st.repeat = None;
    }

    pub fn grab_pointer(&mut self, id: u32) -> bool {
        if let Some(c) = self.st.catcher {
            if self.st.surfs.get(&c).and_then(|s| s.catch_for) == Some(id) {
                return true;
            }
            self.ungrab_pointer();
        }
        let (w, h) = self.st.size;
        let c = self.make(0, 0, w as u32, h as u32, "loka-catcher", Some(id));
        self.st.catcher = Some(c);
        true
    }

    pub fn ungrab_pointer(&mut self) {
        if let Some(c) = self.st.catcher.take() {
            self.destroy(c);
        }
    }

    pub fn destroy(&mut self, id: u32) {
        let Some(s) = self.st.surfs.remove(&id) else { return };
        self.st.by_obj.retain(|_, v| *v != id);
        if self.st.kb_grab == Some(id) {
            self.st.kb_grab = None;
            self.st.repeat = None;
        }
        if self.st.under == Some(id) {
            self.st.under = None;
        }
        for b in &s.bufs {
            b.wl.destroy();
        }
        if let Some(v) = &s.viewport {
            v.destroy();
        }
        drop(s);
        if let Some(c) = self.st.catcher
            && self.st.surfs.get(&c).and_then(|s| s.catch_for) == Some(id)
        {
            self.ungrab_pointer();
        }
        self.st.catcher_region(&self.qh);
    }

    pub fn move_window(&mut self, id: u32, x: i16, y: i16) {
        if let Some(s) = self.st.surfs.get_mut(&id) {
            s.pos = (x as i32, y as i32);
            s.layer.set_margin(y as i32, 0, 0, x as i32);
            s.layer.commit();
        }
        self.st.catcher_region(&self.qh);
    }

    /// Night light: RGB gains for every screen, or None to give the screens back their own ramps.
    pub fn set_gamma(&mut self, gains: Option<(f32, f32, f32)>) {
        self.st.gains = gains;
        if gains.is_none() {
            for g in self.st.gammas.drain(..) {
                g.ctl.destroy();
            }
            return;
        }
        self.st.gamma_attach(&self.qh);
        for g in &self.st.gammas {
            self.st.gamma_apply(g);
        }
    }

    pub fn set_inhibit(&mut self, surf_id: u32, on: bool) {
        if on && self.st.idle_inh.is_none()
            && let (Some(mgr), Some(s)) = (&self.st.idle_mgr, self.st.surfs.get(&surf_id))
        {
            self.st.idle_inh = Some(mgr.create_inhibitor(s.layer.wl_surface(), &self.qh, ()));
        } else if !on && let Some(inh) = self.st.idle_inh.take() {
            inh.destroy();
        }
        let _ = self.queue.flush();
    }

    /// Ask the owner of the clipboard for `mime`; the data comes through the returned pipe.
    pub fn receive_clip(&mut self, mime: &str) -> Option<OwnedFd> {
        let o = self.st.sel.as_ref()?;
        let (r, w) = std::io::pipe().ok()?;
        o.receive(mime, w.as_fd());
        let _ = self.queue.flush();
        drop(w);
        Some(r.into())
    }

    /// Own the clipboard with `data`, offered as each of `mimes`.
    pub fn set_clipboard(&mut self, mimes: &[&str], data: Vec<u8>) {
        let data = Arc::new(data);
        let qh = &self.qh;
        match &self.st.clip {
            Some(ClipDev::Ext(m, d)) => {
                let s = m.create_data_source(qh, data);
                for t in mimes {
                    s.offer((*t).to_owned());
                }
                d.set_selection(Some(&s));
                self.st.sources.push(Source::Ext(s));
            }
            Some(ClipDev::Wlr(m, d)) => {
                let s = m.create_data_source(qh, data);
                for t in mimes {
                    s.offer((*t).to_owned());
                }
                d.set_selection(Some(&s));
                self.st.sources.push(Source::Wlr(s));
            }
            None => {}
        }
        let _ = self.queue.flush();
    }
}

/// Read a pipe to its end, or None past `max` bytes.
pub fn read_capped(fd: OwnedFd, max: u64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    std::fs::File::from(fd).take(max + 1).read_to_end(&mut out).ok()?;
    (out.len() as u64 <= max).then_some(out)
}

impl CompositorHandler for State {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl OutputHandler for State {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }

    fn new_output(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: wl_output::WlOutput) {
        self.update_size();
        if self.gains.is_some() {
            self.gamma_attach(qh);
        }
    }

    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {
        self.update_size();
    }

    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        self.gammas.retain(|g| {
            if g.output == o {
                g.ctl.destroy();
            }
            g.output != o
        });
        self.update_size();
    }
}

impl State {
    fn update_size(&mut self) {
        if let Some(sz) = self.output_size()
            && sz != self.size
        {
            self.size = sz;
            self.events.push_back(Ev::Screen(sz.0, sz.1));
        }
    }
}

impl LayerShellHandler for State {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        // the compositor took the surface away (its screen is gone): it is drawn no more
        if let Some(id) = self.id_of(layer.wl_surface())
            && let Some(s) = self.surfs.get_mut(&id)
        {
            s.configured = false;
        }
    }

    fn configure(&mut self, _: &Connection, qh: &QueueHandle<Self>, layer: &LayerSurface, c: LayerSurfaceConfigure, _: u32) {
        let Some(id) = self.id_of(layer.wl_surface()) else { return };
        let Some(s) = self.surfs.get_mut(&id) else { return };
        let first = !s.configured;
        s.configured = true;
        if s.catch_for.is_some() {
            if c.new_size.0 > 0 && c.new_size.1 > 0 {
                s.size = c.new_size;
            }
            self.catcher_buffer(id, qh);
            self.catcher_region(qh);
        } else if first || s.lost {
            s.lost = false;
            self.events.push_back(Ev::Expose(id));
        }
    }
}

impl SeatHandler for State {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }

    fn new_seat(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: wl_seat::WlSeat) {
        self.clip_attach(qh);
    }

    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, cap: Capability) {
        if cap == Capability::Keyboard && self.keyboard.is_none() {
            self.keyboard = Some(seat.get_keyboard(qh, ()));
        }
        if cap == Capability::Pointer && self.pointer.is_none() {
            let p = seat.get_pointer(qh, ());
            self.cursor = self.cursor_mgr.as_ref().map(|m| m.get_pointer(&p, qh, ()));
            self.pointer = Some(p);
        }
    }

    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, cap: Capability) {
        if cap == Capability::Keyboard
            && let Some(k) = self.keyboard.take()
        {
            k.release();
            self.repeat = None;
        }
        if cap == Capability::Pointer
            && let Some(p) = self.pointer.take()
        {
            if let Some(c) = self.cursor.take() {
                c.destroy();
            }
            p.release();
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl ShmHandler for State {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for State {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}

delegate_compositor!(State);
delegate_output!(State);
delegate_seat!(State);
delegate_shm!(State);
delegate_layer!(State);
delegate_registry!(State);

impl Dispatch<wl_buffer::WlBuffer, Arc<BufData>> for State {
    fn event(st: &mut Self, _: &wl_buffer::WlBuffer, ev: wl_buffer::Event, data: &Arc<BufData>, _: &Connection, _: &QueueHandle<Self>) {
        if let wl_buffer::Event::Release = ev {
            data.busy.store(false, Ordering::Release);
            if let Some(s) = st.surfs.get_mut(&data.id)
                && s.lost
                && s.configured
            {
                s.lost = false;
                st.events.push_back(Ev::Expose(data.id));
            }
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for State {
    fn event(st: &mut Self, _: &wl_pointer::WlPointer, ev: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wl_pointer::Event as E;
        match ev {
            E::Enter { serial, surface, surface_x, surface_y } => {
                st.under = st.id_of(&surface);
                st.at = (surface_x, surface_y);
                if let Some(c) = &st.cursor {
                    c.set_shape(serial, cursor_dev::Shape::Default);
                }
                if let Some(id) = st.under {
                    let (t, x, y) = st.route(id);
                    st.events.push_back(Ev::Motion(t, x, y));
                }
            }
            E::Leave { .. } => {
                if let Some(id) = st.under.take() {
                    let (t, _, _) = st.route(id);
                    st.events.push_back(Ev::Leave(t));
                }
            }
            E::Motion { surface_x, surface_y, .. } => {
                st.at = (surface_x, surface_y);
                if let Some(id) = st.under {
                    let (t, x, y) = st.route(id);
                    st.events.push_back(Ev::Motion(t, x, y));
                }
            }
            E::Button { button, state, .. } => {
                let Some(id) = st.under else { return };
                // evdev BTN_LEFT, BTN_RIGHT, BTN_MIDDLE as X11 buttons 1, 3, 2
                let b = match button {
                    0x110 => 1,
                    0x111 => 3,
                    0x112 => 2,
                    0x113 => 8,
                    0x114 => 9,
                    _ => return,
                };
                let (t, x, y) = st.route(id);
                match state {
                    WEnum::Value(wl_pointer::ButtonState::Pressed) => st.events.push_back(Ev::Press(t, x, y, b)),
                    _ => st.events.push_back(Ev::Release(t, x)),
                }
            }
            E::Axis { axis, value, .. } => {
                let Some(id) = st.under else { return };
                let (t, x, y) = st.route(id);
                // one X11 wheel click (buttons 4 and 5, 6 and 7 sideways) per 15 units, a mouse wheel notch
                let (acc, up, down) = match axis {
                    WEnum::Value(wl_pointer::Axis::VerticalScroll) => (&mut st.scroll.1, 4, 5),
                    WEnum::Value(wl_pointer::Axis::HorizontalScroll) => (&mut st.scroll.0, 6, 7),
                    _ => return,
                };
                *acc += value;
                while acc.abs() >= 15.0 {
                    let b = if *acc < 0.0 { up } else { down };
                    *acc -= 15.0 * acc.signum();
                    st.events.push_back(Ev::Press(t, x, y, b));
                    st.events.push_back(Ev::Release(t, x));
                }
            }
            E::AxisStop { axis, .. } => match axis {
                WEnum::Value(wl_pointer::Axis::VerticalScroll) => st.scroll.1 = 0.0,
                WEnum::Value(wl_pointer::Axis::HorizontalScroll) => st.scroll.0 = 0.0,
                _ => {}
            },
            _ => {}
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for State {
    fn event(st: &mut Self, _: &wl_keyboard::WlKeyboard, ev: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wl_keyboard::Event as E;
        match ev {
            E::Keymap { format, fd, size } => {
                if format == WEnum::Value(wl_keyboard::KeymapFormat::XkbV1) {
                    st.xkb = Xkb::new(fd, size);
                    if st.xkb.is_none() {
                        eprintln!("loka: no keymap (is libxkbcommon.so.0 installed?)");
                    }
                }
            }
            E::Leave { .. } => st.repeat = None,
            E::Key { key, state, .. } => {
                let Some(x) = &st.xkb else { return };
                if state == WEnum::Value(wl_keyboard::KeyState::Pressed) {
                    st.events.push_back(Ev::Key(x.sym(key), st.mods));
                    if x.repeats(key) && st.rate.0 > 0 {
                        st.repeat = Some((key, Instant::now() + Duration::from_millis(st.rate.1.max(0) as u64)));
                    }
                } else if st.repeat.is_some_and(|r| r.0 == key) {
                    st.repeat = None;
                }
            }
            E::Modifiers { mods_depressed, mods_latched, mods_locked, group, .. } => {
                if let Some(x) = &st.xkb {
                    st.mods = x.mods(mods_depressed, mods_latched, mods_locked, group);
                }
            }
            E::RepeatInfo { rate, delay } => st.rate = (rate, delay),
            _ => {}
        }
    }
}

impl Dispatch<wl_region::WlRegion, ()> for State {
    fn event(_: &mut Self, _: &wl_region::WlRegion, _: wl_region::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

/// Interfaces with no events for loka.
macro_rules! quiet {
    ($($t:ty),*) => {$(
        impl Dispatch<$t, ()> for State {
            fn event(_: &mut Self, _: &$t, _: <$t as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}

quiet!(
    wp_viewporter::WpViewporter,
    wp_viewport::WpViewport,
    cursor_mgr::WpCursorShapeManagerV1,
    cursor_dev::WpCursorShapeDeviceV1,
    gamma_mgr::ZwlrGammaControlManagerV1,
    ext_mgr::ExtDataControlManagerV1,
    wlr_mgr::ZwlrDataControlManagerV1
);

impl Dispatch<gamma_ctl::ZwlrGammaControlV1, ()> for State {
    fn event(st: &mut Self, ctl: &gamma_ctl::ZwlrGammaControlV1, ev: gamma_ctl::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            gamma_ctl::Event::GammaSize { size } => {
                if let Some(i) = st.gammas.iter().position(|g| &g.ctl == ctl) {
                    st.gammas[i].size = size;
                    st.gamma_apply(&st.gammas[i]);
                }
            }
            gamma_ctl::Event::Failed => {
                ctl.destroy();
                st.gammas.retain(|g| &g.ctl != ctl);
            }
            _ => {}
        }
    }
}

impl Dispatch<idle_mgr::ZwpIdleInhibitManagerV1, ()> for State {
    fn event(_: &mut Self, _: &idle_mgr::ZwpIdleInhibitManagerV1, _: idle_mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<idle_inh::ZwpIdleInhibitorV1, ()> for State {
    fn event(_: &mut Self, _: &idle_inh::ZwpIdleInhibitorV1, _: idle_inh::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

/// ext-data-control and wlr-data-control are the same protocol under two names.
macro_rules! data_control {
    ($dev:ident, $D:ty, $off:ident, $O:ty, $src:ident, $S:ty, $V:ident) => {
        impl Dispatch<$D, ()> for State {
            fn event(st: &mut Self, _: &$D, ev: $dev::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
                match ev {
                    $dev::Event::Selection { id } => {
                        let mimes = id
                            .as_ref()
                            .and_then(|o| o.data::<Mutex<Vec<String>>>())
                            .map(|m| m.lock().unwrap_or_else(|e| e.into_inner()).clone())
                            .unwrap_or_default();
                        st.selection(id.map(Offer::$V), mimes);
                    }
                    $dev::Event::PrimarySelection { id: Some(o) } => o.destroy(),
                    $dev::Event::Finished => {
                        st.clip = None;
                        st.sel = None;
                    }
                    _ => {}
                }
            }

            event_created_child!(State, $D, [
                $dev::EVT_DATA_OFFER_OPCODE => ($O, Mutex::new(Vec::new())),
            ]);
        }

        impl Dispatch<$O, Mutex<Vec<String>>> for State {
            fn event(_: &mut Self, _: &$O, ev: $off::Event, data: &Mutex<Vec<String>>, _: &Connection, _: &QueueHandle<Self>) {
                if let $off::Event::Offer { mime_type } = ev {
                    data.lock().unwrap_or_else(|e| e.into_inner()).push(mime_type);
                }
            }
        }

        impl Dispatch<$S, Arc<Vec<u8>>> for State {
            fn event(st: &mut Self, s: &$S, ev: $src::Event, data: &Arc<Vec<u8>>, _: &Connection, _: &QueueHandle<Self>) {
                match ev {
                    $src::Event::Send { fd, .. } => {
                        let data = data.clone();
                        let _ = std::thread::Builder::new().name("loka-clip-send".into()).stack_size(64 * 1024).spawn(move || {
                            let _ = std::fs::File::from(fd).write_all(&data);
                        });
                    }
                    $src::Event::Cancelled => {
                        s.destroy();
                        let id = s.id();
                        st.sources.retain(|x| x.id() != id);
                    }
                    _ => {}
                }
            }
        }
    };
}

data_control!(
    ext_dev,
    ext_dev::ExtDataControlDeviceV1,
    ext_off,
    ext_off::ExtDataControlOfferV1,
    ext_src,
    ext_src::ExtDataControlSourceV1,
    Ext
);
data_control!(
    wlr_dev,
    wlr_dev::ZwlrDataControlDeviceV1,
    wlr_off,
    wlr_off::ZwlrDataControlOfferV1,
    wlr_src,
    wlr_src::ZwlrDataControlSourceV1,
    Wlr
);

/// The character a keysym types, if it types one (Latin-1 and the Unicode keysyms).
pub fn keysym_char(ks: u32) -> Option<char> {
    match ks {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(ks),
        0x0100_0000..=0x0110_ffff => char::from_u32(ks - 0x0100_0000),
        _ => None,
    }
}

#[cfg(test)]
mod keysym_tests {
    use super::keysym_char;

    #[test]
    fn keysyms_map_to_chars() {
        assert_eq!(keysym_char(0x61), Some('a'));
        assert_eq!(keysym_char(0x41), Some('A'));
        assert_eq!(keysym_char(0xe9), Some('é'));
        assert_eq!(keysym_char(0x0100_0c05), Some('అ'));
        assert_eq!(keysym_char(0xff0d), None);
    }
}
