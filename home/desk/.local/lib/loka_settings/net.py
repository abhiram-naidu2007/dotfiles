"""Wi-Fi, Network (the cable, the hotspot, VPN) and Bluetooth."""
import json
import os
import re
import shutil
import subprocess

from gi.repository import Adw, GLib, Gtk, NM

from .base import (
    bg, HOME, info_row, link_row, out, Pane, run, Section, spawn, tile,
)


# -- Wi-Fi --------------------------------------------------------------

def ap_ssid(ap):
    b = ap.get_ssid()
    return NM.utils_ssid_to_utf8(b.get_data()) if b else ""


def ap_secure(ap):
    return bool(ap.get_flags() & 0x1 or ap.get_wpa_flags() or ap.get_rsn_flags())


def ap_enterprise(ap):
    return bool((ap.get_wpa_flags() | ap.get_rsn_flags()) & 0x200)


def signal_icon(s):
    lvl = "excellent" if s > 75 else "good" if s > 50 else "ok" if s > 25 else "weak"
    return f"network-wireless-signal-{lvl}-symbolic"


def ip4_of(dev):
    c = dev.get_ip4_config() if dev else None
    if not c:
        return "", "", []
    a = c.get_addresses()
    ip = f"{a[0].get_address()}/{a[0].get_prefix()}" if a else ""
    return ip, c.get_gateway() or "", list(c.get_nameservers() or [])


class Wifi(Pane):
    id, title, icon, color, group = "wifi", "Wi-Fi", "network-wireless-symbolic", "blue", 0
    keywords = "wireless network ssid password join internet scan known forget"

    def build(self):
        self.nm = self.win.nm
        p = Adw.PreferencesPage()
        top = Adw.PreferencesGroup()
        self.sw = Adw.SwitchRow(title="Wi-Fi")
        self.sw.add_prefix(tile(self.icon, self.color, 32))
        self.sw_handler = self.sw.connect("notify::active", self.on_switch)
        top.add(self.sw)
        self.cur = Adw.ExpanderRow(title="Not connected")
        self.cur_icon = Gtk.Image.new_from_icon_name("network-wireless-offline-symbolic")
        self.cur.add_prefix(self.cur_icon)
        self.details = {k: info_row(k, copy=True) for k in ("IP address", "Router", "DNS", "Security", "Channel", "Link speed", "Hardware address")}
        for r in self.details.values():
            self.cur.add_row(r)
        disc = Adw.ButtonRow(title="Disconnect")
        disc.add_css_class("destructive-action")
        disc.connect("activated", lambda *_: self.disconnect())
        self.cur.add_row(disc)
        top.add(self.cur)
        p.add(top)
        self.nets = Section(p, "Other networks")
        scan = Gtk.Button(icon_name="view-refresh-symbolic", tooltip_text="Look for networks", valign=Gtk.Align.CENTER)
        scan.add_css_class("flat")
        scan.connect("clicked", lambda *_: self.scan())
        self.spinner = Adw.Spinner(visible=False)
        hb = Gtk.Box(spacing=6)
        hb.append(self.spinner)
        hb.append(scan)
        self.nets.g.set_header_suffix(hb)
        self.known = Section(p, "Known networks", "Networks this laptop joins by itself.")
        more = Adw.PreferencesGroup()
        more.add(link_row("Join a hidden network…", "", self.hidden, "go-next-symbolic"))
        more.add(link_row("Advanced connection settings…", "Proxies, fixed addresses, enterprise Wi-Fi", ["nm-connection-editor"]))
        p.add(more)
        for sig in ("notify::wireless-enabled", "notify::active-connections", "device-added", "device-removed", "connection-added", "connection-removed"):
            self.nm.connect(sig, lambda *_: self.later())
        self.hooked = set()
        self.refresh()
        return p

    def dev(self):
        for d in self.nm.get_devices():
            if d.get_device_type() == NM.DeviceType.WIFI and d.get_iface() != "ap0":
                if d.get_iface() not in self.hooked:
                    self.hooked.add(d.get_iface())
                    for sig in ("access-point-added", "access-point-removed", "state-changed", "notify::active-access-point"):
                        d.connect(sig, lambda *_: self.later())
                return d
        return None

    def later(self):
        if getattr(self, "_t", 0):
            return
        def go():
            self._t = 0
            self.refresh()
            return False
        self._t = GLib.timeout_add(300, go)

    def shown(self):
        if self.widget:
            self.scan()

    def on_switch(self, w, _p):
        spawn(["nmcli", "radio", "wifi", "on" if w.get_active() else "off"])

    def scan(self):
        d = self.dev()
        if not d or not self.nm.wireless_get_enabled():
            return
        self.spinner.set_visible(True)

        def done(dev, res):
            try:
                dev.request_scan_finish(res)
            except GLib.Error:
                pass  # scanned a moment ago: NetworkManager says so; the list is fresh anyway
            GLib.timeout_add(3000, lambda: (self.spinner.set_visible(False), self.refresh(), False)[2])
        d.request_scan_async(None, done)

    def refresh(self):
        d = self.dev()
        on = self.nm.wireless_get_enabled()
        self.sw.handler_block(self.sw_handler)
        self.sw.set_active(on)
        self.sw.handler_unblock(self.sw_handler)
        self.sw.set_subtitle("" if d else "No Wi-Fi card")
        ap = d.get_active_access_point() if d else None
        cur = ap_ssid(ap) if ap else ""
        if ap:
            self.cur.set_title(cur)
            self.cur_icon.set_from_icon_name(signal_icon(ap.get_strength()))
            ip, gw, dns = ip4_of(d)
            st = d.get_state()
            self.cur.set_subtitle("Connected" if st == NM.DeviceState.ACTIVATED else "Connecting…")
            f = ap.get_frequency()
            ch = (f - 2407) // 5 if f < 3000 else (f - 5000) // 5
            vals = {"IP address": ip or "—", "Router": gw or "—", "DNS": ", ".join(dns) or "—",
                    "Security": ("WPA3" if ap.get_rsn_flags() & 0x400 else "WPA2" if ap.get_rsn_flags() else "WPA" if ap.get_wpa_flags() else "WEP" if ap.get_flags() & 1 else "None"),
                    "Channel": f"{ch} ({f / 1000:.1f} GHz)", "Link speed": f"{d.get_bitrate() // 1000} Mbit/s",
                    "Hardware address": d.get_hw_address() or "—"}
            for k, v in vals.items():
                self.details[k].value.set_label(v)
        else:
            self.cur.set_title("Not connected" if on else "Wi-Fi is off")
            self.cur.set_subtitle("")
            self.cur_icon.set_from_icon_name("network-wireless-offline-symbolic")
        self.cur.set_sensitive(bool(ap))
        self.cur.set_visible(on)
        # networks in range, the strongest of each name
        best = {}
        if d and on:
            for a in d.get_access_points():
                s = ap_ssid(a)
                if s and s != cur and (s not in best or a.get_strength() > best[s].get_strength()):
                    best[s] = a
        known = {self.conn_ssid(c): c for c in self.wifi_conns()}
        rows = []
        for s, a in sorted(best.items(), key=lambda kv: (kv[0] not in known, -kv[1].get_strength())):
            r = Adw.ActionRow(title=s, activatable=True)
            r.add_prefix(Gtk.Image.new_from_icon_name(signal_icon(a.get_strength())))
            if s in known:
                r.set_subtitle("Known")
            if ap_secure(a):
                r.add_suffix(Gtk.Image.new_from_icon_name("system-lock-screen-symbolic"))
            r.connect("activated", lambda _r, a=a, s=s: self.join(a, s, known.get(s)))
            rows.append(r)
        self.nets.set(rows)
        self.nets.g.set_visible(bool(on))
        krows = []
        for s, c in sorted(known.items()):
            r = Adw.ActionRow(title=s, subtitle="Connected" if s == cur else "")
            b = Gtk.Button(label="Forget", valign=Gtk.Align.CENTER)
            b.add_css_class("flat")
            b.connect("clicked", lambda _b, c=c, s=s: self.forget(c, s))
            r.add_suffix(b)
            krows.append(r)
        self.known.set(krows)

    def wifi_conns(self):
        return [c for c in self.nm.get_connections() if c.get_connection_type() == "802-11-wireless"
                and c.get_setting_wireless() and c.get_setting_wireless().get_mode() in (None, "infrastructure")]

    @staticmethod
    def conn_ssid(c):
        b = c.get_setting_wireless().get_ssid()
        return NM.utils_ssid_to_utf8(b.get_data()) if b else c.get_id()

    def join(self, ap, ssid, known):
        d = self.dev()
        if known:
            self.nm.activate_connection_async(known, d, None, None, self.activated(ssid, False))
        elif ap_enterprise(ap):
            self.toast(f"{ssid} needs a user name: use Advanced connection settings")
        elif ap_secure(ap):
            self.ask_password(ssid, lambda pw: self.add(ssid, pw, ap))
        else:
            self.add(ssid, None, ap)

    def add(self, ssid, pw, ap=None, hidden=False):
        c = NM.SimpleConnection.new()
        s_con = NM.SettingConnection(id=ssid, uuid=NM.utils_uuid_generate(), type="802-11-wireless")
        s_wifi = NM.SettingWireless(ssid=GLib.Bytes.new(ssid.encode()), hidden=hidden)
        c.add_setting(s_con)
        c.add_setting(s_wifi)
        if pw:
            sae = ap is not None and ap.get_rsn_flags() & 0x400 and not ap.get_rsn_flags() & 0x100
            c.add_setting(NM.SettingWirelessSecurity(key_mgmt="sae" if sae else "wpa-psk", psk=pw))
        self.nm.add_and_activate_connection_async(c, self.dev(), ap.get_path() if ap else None, None, self.activated(ssid, True))

    def activated(self, ssid, new):
        def cb(client, res):
            try:
                ac = client.add_and_activate_connection_finish(res) if new else client.activate_connection_finish(res)
            except GLib.Error as e:
                self.toast(f"Could not join {ssid}: {e.message}")
                return

            hid = [None]

            def watch(a, _p=None):
                st = a.get_state()
                if st == NM.ActiveConnectionState.ACTIVATED:
                    if hid[0] is not None:
                        a.disconnect(hid[0])
                        hid[0] = None
                    self.toast(f"Connected to {ssid}")
                elif st == NM.ActiveConnectionState.DEACTIVATED:
                    if hid[0] is not None:
                        a.disconnect(hid[0])
                        hid[0] = None
                    self.toast(f"Could not join {ssid}" + (": wrong password?" if new else ""))
                    rc = a.get_connection()
                    if new and rc:
                        rc.delete_async(None, None, None)  # leave no broken profile behind
            hid[0] = ac.connect("notify::state", watch)
        return cb

    def ask_password(self, ssid, done, hidden=False):
        dlg = Adw.AlertDialog(heading=f"Join “{ssid}”" if not hidden else "Join a hidden network",
                              body="Enter the network's password." if not hidden else "Enter the network's name and password.")
        box = Gtk.ListBox(css_classes=["boxed-list"])
        name = Adw.EntryRow(title="Network name")
        pw = Adw.PasswordEntryRow(title="Password")
        if hidden:
            box.append(name)
        box.append(pw)
        dlg.set_extra_child(box)
        dlg.add_response("cancel", "Cancel")
        dlg.add_response("join", "Join")
        dlg.set_response_appearance("join", Adw.ResponseAppearance.SUGGESTED)
        dlg.set_default_response("join")
        pw.connect("entry-activated", lambda *_: dlg.response("join"))

        def resp(_d, r):
            if r == "join":
                done((name.get_text(), pw.get_text()) if hidden else pw.get_text())
        dlg.connect("response", resp)
        dlg.present(self.win)
        GLib.idle_add(lambda: ((name if hidden else pw).grab_focus(), False)[1])

    def hidden(self):
        self.ask_password("", lambda v: v[0] and self.add(v[0], v[1] or None, None, hidden=True), hidden=True)

    def disconnect(self):
        d = self.dev()
        if d:
            d.disconnect_async(None, None, None)

    def forget(self, c, ssid):
        dlg = Adw.AlertDialog(heading=f"Forget “{ssid}”?", body="This laptop stops joining it by itself, and its password is deleted.")
        dlg.add_response("cancel", "Cancel")
        dlg.add_response("forget", "Forget")
        dlg.set_response_appearance("forget", Adw.ResponseAppearance.DESTRUCTIVE)
        dlg.connect("response", lambda _d, r: r == "forget" and c.delete_async(None, None, None))
        dlg.present(self.win)


# -- Network: Ethernet, hotspot, VPN --------------------------------------

def probe_internet(iface):
    """Does traffic out of iface reach the internet? If not, does a sign-in page stand in the way?
    -> (internet, login_url). `desk net probe` decides, the same check loka and the Wi-Fi
    sign-in prompt use."""
    line = out([str(HOME / ".local/bin/desk"), "net", "probe", iface], 12)
    word, _, url = line.strip().partition(" ")
    if word == "online":
        return True, ""
    return False, url if word == "portal" and url.startswith(("http://", "https://")) else ""


class Network(Pane):
    id, title, icon, color, group = "network", "Network", "network-wired-symbolic", "blue", 0
    keywords = "ethernet cable lan hotspot tethering share internet vpn tailscale login portal address"

    def build(self):
        self.nm = self.win.nm
        p = Adw.PreferencesPage()
        # Ethernet
        self.eth_g = Adw.PreferencesGroup(title="Ethernet")
        self.eth = Adw.ActionRow(title="Ethernet")
        self.eth.add_prefix(tile("network-wired-symbolic", "blue", 32))
        self.eth_state = Gtk.Label(css_classes=["dim-label"])
        self.eth.add_suffix(self.eth_state)
        self.eth_g.add(self.eth)
        self.eth_login = link_row("Sign in to this network", "The cable's network asks for a login before it gives internet", lambda: None)
        self.eth_login.set_visible(False)
        self.eth_g.add(self.eth_login)
        self.eth_info = {k: info_row(k, copy=True) for k in ("IP address", "Router", "DNS", "Connection")}
        for r in self.eth_info.values():
            self.eth_g.add(r)
        p.add(self.eth_g)
        # Hotspot
        hs = Adw.PreferencesGroup(title="Personal Hotspot", description="Share this laptop's internet over Wi-Fi.")
        self.hs_sw = Adw.SwitchRow(title="Personal Hotspot")
        self.hs_sw.add_prefix(tile("network-wireless-hotspot-symbolic", "green", 32))
        self.hs_handler = self.hs_sw.connect("notify::active", self.hs_toggle)
        hs.add(self.hs_sw)
        self.hs_name = Adw.EntryRow(title="Network name", show_apply_button=True)
        self.hs_name.connect("apply", lambda w: self.hs_rename(w.get_text()))
        hs.add(self.hs_name)
        self.hs_pw = Adw.ActionRow(title="Password")
        self.hs_pw_lbl = Gtk.Label(label="••••••••••••", selectable=True, css_classes=["dim-label"])
        eye = Gtk.ToggleButton(icon_name="view-reveal-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Show password")
        eye.connect("toggled", lambda b: self.hs_pw_lbl.set_label(self.hs_pass if b.get_active() and self.hs_pass else "••••••••••••"))
        self.hs_pw.add_suffix(self.hs_pw_lbl)
        self.hs_pw.add_suffix(eye)
        hs.add(self.hs_pw)
        self.hs_code_row = Adw.PreferencesRow(activatable=False)
        cb = Gtk.Box(spacing=18, margin_top=14, margin_bottom=14, margin_start=14, margin_end=14)
        self.hs_code = Gtk.Label(css_classes=["joincode"], valign=Gtk.Align.CENTER)
        cb.append(self.hs_code)
        t = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=4, valign=Gtk.Align.CENTER)
        t.append(Gtk.Label(label="Scan to join", xalign=0, css_classes=["title-3"]))
        t.append(Gtk.Label(label="Point a phone's camera at the code.", xalign=0, wrap=True, css_classes=["dim-label"]))
        cb.append(t)
        self.hs_code_row.set_child(cb)
        hs.add(self.hs_code_row)
        p.add(hs)
        self.hs_pass = ""
        # VPN
        vpn = Adw.PreferencesGroup(title="VPN")
        self.ts = Adw.SwitchRow(title="Tailscale")
        self.ts.add_prefix(tile("network-vpn-symbolic", "indigo", 32))
        self.ts_handler = self.ts.connect("notify::active", self.ts_toggle)
        vpn.add(self.ts)
        p.add(vpn)
        self.vpn_g = vpn
        more = Adw.PreferencesGroup()
        more.add(link_row("Advanced connection settings…", "Fixed addresses, proxies, other VPNs", ["nm-connection-editor"]))
        p.add(more)
        for sig in ("notify::active-connections", "device-added", "device-removed", "notify::connectivity"):
            self.nm.connect(sig, lambda *_: self.later())
        self.refresh()
        return p

    def later(self):
        if getattr(self, "_t", 0):
            return
        def go():
            self._t = 0
            self.refresh()
            return False
        self._t = GLib.timeout_add(400, go)

    def shown(self):
        if self.widget:
            self.refresh()

    def eth_dev(self):
        return next((d for d in self.nm.get_devices() if d.get_device_type() == NM.DeviceType.ETHERNET), None)

    def refresh(self):
        d = self.eth_dev()
        self.eth_g.set_visible(d is not None)
        if d:
            ac = d.get_active_connection()
            ip, gw, dns = ip4_of(d)
            sharing = False
            if ac and ac.get_connection():
                s4 = ac.get_connection().get_setting_ip4_config()
                sharing = bool(s4 and s4.get_method() == "shared")
            active = d.get_state() == NM.DeviceState.ACTIVATED
            if not d.get_carrier():
                state, sub = "No cable", ""
            elif sharing:
                state, sub = "Sharing", f"This laptop is the router for what is plugged in ({ac.get_id()})"
            elif active:
                state, sub = "Checking…", ""
            else:
                state, sub = "Connecting…", ""
            self.eth_state.set_label(state)
            self.eth.set_subtitle(sub)
            vals = {"IP address": ip or "—", "Router": gw or "—", "DNS": ", ".join(dns) or "—", "Connection": ac.get_id() if ac else "—"}
            for k, v in vals.items():
                self.eth_info[k].value.set_label(v)
                self.eth_info[k].set_visible(active)
            self.eth_login.set_visible(False)
            if active and not sharing:
                iface, default = d.get_iface(), bool(ac and ac.get_default())
                bg(lambda: probe_internet(iface), lambda r: self.eth_probed(r, default))
        bg(lambda: out([str(HOME / ".local/bin/hotspot"), "status"]), self.hs_status)
        bg(self.ts_read, self.ts_status)

    def eth_probed(self, r, default):
        if not r:
            return
        internet, url = r
        if internet:
            self.eth_state.set_label("Connected")
            self.eth.set_subtitle("Internet comes over the cable" if default else "Internet works; Wi-Fi is used first")
        elif url:
            self.eth_state.set_label("Sign-in needed")
            self.eth.set_subtitle("The network blocks the internet until you log in")
            self.eth_login.set_visible(True)
            try:
                self.eth_login.disconnect_by_func(self._open_login)
            except TypeError:
                pass
            self._login_url = url
            self.eth_login.connect("activated", self._open_login)
        else:
            self.eth_state.set_label("No internet")
            self.eth.set_subtitle("The cable has an address but nothing gets through")

    def _open_login(self, *_):
        Gtk.UriLauncher.new(self._login_url).launch(self.win, None, None, None)

    def hs_status(self, s):
        s = s or "unavailable hotspot command missing"
        on = s.startswith("on ")
        self.hs_sw.handler_block(self.hs_handler)
        self.hs_sw.set_active(on)
        self.hs_sw.handler_unblock(self.hs_handler)
        self.hs_sw.set_sensitive(on or not s.startswith("unavailable"))
        if on:
            parts = s[3:].rsplit(" ", 2)
            n = int(parts[1]) if len(parts) == 3 and parts[1].isdigit() else 0
            self.hs_sw.set_subtitle("No one has joined yet" if n == 0 else "1 device joined" if n == 1 else f"{n} devices joined")
        elif s.startswith("unavailable"):
            self.hs_sw.set_subtitle(s.split(" ", 1)[1].capitalize())
        else:
            self.hs_sw.set_subtitle("Off")

        if s.startswith("unavailable"):
            self.hs_name.set_sensitive(False)
            self.hs_pw.set_visible(False)
            self.hs_code_row.set_visible(False)
            return
        self.hs_name.set_sensitive(True)

        def details():
            name = out([str(HOME / ".local/bin/hotspot"), "name"])
            pw = out([str(HOME / ".local/bin/hotspot"), "password"])
            code = out([str(HOME / ".local/bin/hotspot"), "qr"]) if on else ""
            return name, pw, code

        def show(r):
            name, pw, code = r or ("", "", "")
            if not self.hs_name.has_focus():
                self.hs_name.set_text(name)
            self.hs_pass = pw
            self.hs_pw.set_visible(bool(pw))
            # nmcli prints the join code as half-block characters: keep only those lines
            lines = [ln for ln in code.splitlines() if ln.strip() and set(ln.strip()) <= set("█▀▄ ")]
            self.hs_code.set_label("\n".join(lines))
            self.hs_code_row.set_visible(on and bool(lines))
        bg(details, show)

    def hs_toggle(self, w, _p):
        self.hs_sw.set_sensitive(False)
        self.hs_sw.set_subtitle("Turning on…" if w.get_active() else "Turning off…")

        def done(r):
            ok, msg = r or (False, "")
            if not ok and w.get_active():
                self.toast(msg or "The hotspot did not start")
            self.refresh()
        env = {**os.environ, "HOTSPOT_QUIET": "1"}
        argv = [str(HOME / ".local/bin/hotspot"), "on" if w.get_active() else "off"]

        def go():
            try:
                p = subprocess.run(argv, capture_output=True, text=True, timeout=40, env=env)
                return p.returncode == 0, p.stderr.strip().removeprefix("hotspot: ")
            except (OSError, subprocess.SubprocessError) as e:
                return False, str(e)
        bg(go, done)

    def hs_rename(self, name):
        name = name.strip()
        if name:
            bg(lambda: run([str(HOME / ".local/bin/hotspot"), "name", name]), lambda _r: self.toast(f"Hotspot name: {name}"))

    @staticmethod
    def ts_read():
        if not shutil.which("tailscale"):
            return None
        ok, j = run(["tailscale", "status", "--json"], 5)
        try:
            v = json.loads(j)
        except ValueError:
            return (False, "", "")
        ips = (v.get("Self") or {}).get("TailscaleIPs") or [""]
        return (v.get("BackendState") == "Running", ips[0], v.get("BackendState", ""))

    def ts_status(self, r):
        self.vpn_g.set_visible(r is not None)
        if r is None:
            return
        on, ip, state = r
        self.ts.handler_block(self.ts_handler)
        self.ts.set_active(on)
        self.ts.handler_unblock(self.ts_handler)
        self.ts.set_sensitive(True)
        self.ts.set_subtitle(f"Connected · {ip}" if on else ("Signed out: run `tailscale up` once" if state == "NeedsLogin" else "Off"))

    def ts_toggle(self, w, _p):
        on = w.get_active()
        w.set_sensitive(False)

        def done(r):
            ok, err = r
            if not ok:
                self.toast("Tailscale: " + ("run ./install.sh network once (it makes you its operator)" if "denied" in err or "operator" in err else err or "failed"))
            self.refresh()

        def go():
            try:
                p = subprocess.run(["tailscale", "up" if on else "down"], capture_output=True, text=True, timeout=20)
                return p.returncode == 0, p.stderr.strip().splitlines()[0] if p.stderr.strip() else ""
            except (OSError, subprocess.SubprocessError) as e:
                return False, str(e)
        bg(go, done)


# -- Bluetooth --------------------------------------------------------------

class Bluetooth(Pane):
    id, title, icon, color, group = "bluetooth", "Bluetooth", "bluetooth-symbolic", "blue", 0
    keywords = "headphones earbuds mouse keyboard pair connect devices"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        self.sw = Adw.SwitchRow(title="Bluetooth")
        self.sw.add_prefix(tile(self.icon, self.color, 32))
        self.h = self.sw.connect("notify::active", lambda w, _p: bg(lambda: run(["bluetoothctl", "power", "on" if w.get_active() else "off"]), lambda _r: self.refresh()))
        g.add(self.sw)
        p.add(g)
        self.devs = Section(p, "My devices")
        more = Adw.PreferencesGroup()
        more.add(link_row("Add a new device…", "Pair headphones, a mouse or a keyboard", ["blueman-manager"]))
        p.add(more)
        self.refresh()
        return p

    def shown(self):
        if self.widget:
            self.refresh()

    @staticmethod
    def read():
        ok, show = run(["bluetoothctl", "show"], 4)
        if not ok:
            return None
        powered = "Powered: yes" in show
        name = re.search(r"Alias: (.*)", show)
        devs = []
        for line in out(["bluetoothctl", "devices", "Paired"], 4).splitlines():
            m = re.match(r"Device (\S+) (.*)", line)
            if not m:
                continue
            info = out(["bluetoothctl", "info", m.group(1)], 4)
            bat = re.search(r"Battery Percentage: \S+ \((\d+)\)", info)
            icon = re.search(r"Icon: (\S+)", info)
            devs.append({"mac": m.group(1), "name": m.group(2), "connected": "Connected: yes" in info,
                         "battery": int(bat.group(1)) if bat else None, "icon": icon.group(1) if icon else "bluetooth"})
        return powered, name.group(1) if name else "", devs

    def refresh(self):
        bg(self.read, self.show)

    def show(self, r):
        if r is None:
            self.sw.set_subtitle("No Bluetooth adapter")
            self.sw.set_sensitive(False)
            self.devs.set([])
            return
        powered, name, devs = r
        self.sw.handler_block(self.h)
        self.sw.set_active(powered)
        self.sw.handler_unblock(self.h)
        self.sw.set_subtitle(f"Others see this laptop as “{name}”" if powered and name else "")
        rows = []
        for d in devs if powered else []:
            sub = "Connected" if d["connected"] else "Not connected"
            if d["battery"] is not None:
                sub += f" · battery {d['battery']} %"
            r = Adw.ActionRow(title=d["name"], subtitle=sub)
            r.add_prefix(Gtk.Image.new_from_icon_name(f"{d['icon']}-symbolic" if d["icon"] != "bluetooth" else "bluetooth-symbolic"))
            b = Gtk.Button(label="Disconnect" if d["connected"] else "Connect", valign=Gtk.Align.CENTER)
            b.add_css_class("flat")
            b.connect("clicked", self.connect_dev, d)
            r.add_suffix(b)
            rows.append(r)
        self.devs.set(rows)

    def connect_dev(self, b, d):
        b.set_sensitive(False)
        b.set_label("Disconnecting…" if d["connected"] else "Connecting…")

        def done(r):
            if not r or not r[0]:
                self.toast(f"Could not {'disconnect' if d['connected'] else 'connect'} {d['name']}")
            self.refresh()
        bg(lambda: run(["bluetoothctl", "disconnect" if d["connected"] else "connect", d["mac"]], 20), done)
