//! What the compositor sends: the smithay handlers and the Dispatch impls for every protocol
//! object loka uses (pointer, keyboard, gamma, idle inhibit, data-control).
use super::*;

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
        let now = self.read_screens();
        if now == self.screens {
            return;
        }
        self.screens = now;
        if let Some(s) = self.screens.first() {
            self.size = s.size;
            self.events.push_back(Ev::Screens);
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
            s.gone = true;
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
            E::AxisValue120 { axis, value120 } => {
                let Some(id) = st.under else { return };
                let (t, x, y) = st.route(id);
                let (acc, disc, up, down) = match axis {
                    WEnum::Value(wl_pointer::Axis::VerticalScroll) => (&mut st.scroll_120.1, &mut st.scroll_discrete.1, 4, 5),
                    WEnum::Value(wl_pointer::Axis::HorizontalScroll) => (&mut st.scroll_120.0, &mut st.scroll_discrete.0, 6, 7),
                    _ => return,
                };
                *disc = true;
                *acc += value120;
                while acc.abs() >= 120 {
                    let b = if *acc < 0 { up } else { down };
                    *acc -= 120 * acc.signum();
                    st.events.push_back(Ev::Press(t, x, y, b));
                    st.events.push_back(Ev::Release(t, x));
                }
            }
            E::Axis { axis, value, .. } => {
                let Some(id) = st.under else { return };
                let (t, x, y) = st.route(id);
                let (acc, disc, up, down) = match axis {
                    WEnum::Value(wl_pointer::Axis::VerticalScroll) => (&mut st.scroll.1, st.scroll_discrete.1, 4, 5),
                    WEnum::Value(wl_pointer::Axis::HorizontalScroll) => (&mut st.scroll.0, st.scroll_discrete.0, 6, 7),
                    _ => return,
                };
                if disc {
                    return;
                }
                // Continuous trackpad scroll: 24 units per step prevents skipping on light flicks.
                *acc += value;
                while acc.abs() >= 24.0 {
                    let b = if *acc < 0.0 { up } else { down };
                    *acc -= 24.0 * acc.signum();
                    st.events.push_back(Ev::Press(t, x, y, b));
                    st.events.push_back(Ev::Release(t, x));
                }
            }
            E::Frame => {
                st.scroll_discrete = (false, false);
            }
            E::AxisStop { axis, .. } => match axis {
                WEnum::Value(wl_pointer::Axis::VerticalScroll) => {
                    st.scroll.1 = 0.0;
                    st.scroll_120.1 = 0;
                    st.scroll_discrete.1 = false;
                }
                WEnum::Value(wl_pointer::Axis::HorizontalScroll) => {
                    st.scroll.0 = 0.0;
                    st.scroll_120.0 = 0;
                    st.scroll_discrete.0 = false;
                }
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
