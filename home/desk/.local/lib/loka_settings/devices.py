"""Sound, Displays, Battery, Keyboard and Trackpad."""
import json
import re
from pathlib import Path

from gi.repository import Adw, GLib, Gtk

from .base import (
    atomic_write, bg, DISPLAY_JSON, DISPLAY_KDL, display_kdl, info_row, INPUT_DEFAULTS,
    INPUT_JSON, input_kdl, link_row, out, Pane, read_json, scale_row, shell_cfg, shell_set,
    spawn, switch_row, tile, toggle_group, write_niri,
)


# -- Sound ---------------------------------------------------------------

class Sound(Pane):
    id, title, icon, color, group = "sound", "Sound", "audio-volume-high-symbolic", "pink", 1
    keywords = "volume speaker output input microphone headphones alert effects mute"

    def build(self):
        p = Adw.PreferencesPage()
        o = Adw.PreferencesGroup(title="Output")
        self.out_dev = Adw.ComboRow(title="Play sound through")
        self.out_dev.add_prefix(tile("audio-speakers-symbolic", "pink", 32))
        o.add(self.out_dev)
        self.out_vol = scale_row("Output volume", "", 0, 100, 50, lambda v: spawn(["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", f"{v:.0f}%"]))
        o.add(self.out_vol)
        self.mute = switch_row("Mute", "", False, lambda on: spawn(["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "1" if on else "0"]))
        o.add(self.mute)
        p.add(o)
        i = Adw.PreferencesGroup(title="Input")
        self.in_dev = Adw.ComboRow(title="Use for input")
        self.in_dev.add_prefix(tile("audio-input-microphone-symbolic", "pink", 32))
        i.add(self.in_dev)
        self.in_vol = scale_row("Input volume", "", 0, 100, 50, lambda v: spawn(["wpctl", "set-volume", "@DEFAULT_AUDIO_SOURCE@", f"{v:.0f}%"]))
        i.add(self.in_vol)
        p.add(i)
        e = Adw.PreferencesGroup(title="Sound effects")
        e.add(switch_row("Play sound effects", "Clicks, toggles, notifications and alerts from the desktop", shell_cfg()["sounds"], lambda on: shell_set(sounds=on)))
        p.add(e)
        more = Adw.PreferencesGroup()
        more.add(link_row("Every app and device…", "Per-app volume, profiles, ports", ["pavucontrol"]))
        p.add(more)
        self.h_out = self.out_dev.connect("notify::selected", lambda w, _p: self.pick(w, "sink"))
        self.h_in = self.in_dev.connect("notify::selected", lambda w, _p: self.pick(w, "source"))
        self.sinks, self.sources = [], []
        self.refresh()
        return p

    def shown(self):
        if self.widget:
            self.refresh()

    @staticmethod
    def read():
        def lst(kind):
            try:
                d = json.loads(out(["pactl", "-f", "json", "list", kind], 5) or "[]")
            except ValueError:
                d = []
            return [(x["name"], x.get("description", x["name"])) for x in d if not x["name"].endswith(".monitor")]

        def vol(target):
            v = out(["wpctl", "get-volume", target], 3)
            m = re.search(r"([\d.]+)", v)
            return (float(m.group(1)) * 100 if m else 0.0), "MUTED" in v
        return (lst("sinks"), out(["pactl", "get-default-sink"], 3), vol("@DEFAULT_AUDIO_SINK@"),
                lst("sources"), out(["pactl", "get-default-source"], 3), vol("@DEFAULT_AUDIO_SOURCE@"))

    def refresh(self):
        bg(self.read, self.show)

    def show(self, r):
        if not r:
            return
        sinks, dsink, (ov, muted), sources, dsrc, (iv, _m) = r
        for combo, h, items, cur, attr in ((self.out_dev, self.h_out, sinks, dsink, "sinks"), (self.in_dev, self.h_in, sources, dsrc, "sources")):
            combo.handler_block(h)
            combo.set_model(Gtk.StringList.new([desc for _n, desc in items]))
            names = [n for n, _d in items]
            if cur in names:
                combo.set_selected(names.index(cur))
            setattr(self, attr, names)
            combo.handler_unblock(h)
        self.out_vol.quiet(min(ov, 100))
        self.in_vol.quiet(min(iv, 100))
        self.mute.set_active(muted)

    def pick(self, w, kind):
        names = self.sinks if kind == "sink" else self.sources
        i = w.get_selected()
        if 0 <= i < len(names):
            spawn(["pactl", f"set-default-{kind}", names[i]])


# -- Displays --------------------------------------------------------------

class Displays(Pane):
    id, title, icon, color, group = "displays", "Displays", "video-display-symbolic", "blue", 1
    keywords = "screen resolution refresh rate hz scale size text larger night shift light warm monitor"

    def build(self):
        self.page = Adw.PreferencesPage()
        self.outs = []
        self.groups = []
        night = Adw.PreferencesGroup(title="Night Shift", description="Warmer colours in the evening, easier on the eyes.")
        c = shell_cfg()
        night.add(switch_row("Night Shift", "", c["night_light"], lambda on: shell_set(night_light=on)))
        hours = [f"{h:02}:00" for h in range(24)]
        fr = Adw.ComboRow(title="From", model=Gtk.StringList.new(hours))
        fr.set_selected(int(c["night_from"]) % 24)
        fr.connect("notify::selected", lambda w, _p: shell_set(night_from=w.get_selected()))
        to = Adw.ComboRow(title="To", model=Gtk.StringList.new(hours))
        to.set_selected(int(c["night_to"]) % 24)
        to.connect("notify::selected", lambda w, _p: shell_set(night_to=w.get_selected()))
        night.add(fr)
        night.add(to)
        # warmer = lower kelvin: the slider runs from less warm to more warm
        night.add(scale_row("Colour temperature", "", 0, 100, (6000 - c["night_k"]) / 35, lambda v: shell_set(night_k=int(6000 - v * 35)), left="Less warm", right="More warm"))
        self.night = night
        self.refresh()
        return self.page

    def refresh(self):
        def read():
            try:
                return json.loads(out(["niri", "msg", "--json", "outputs"], 4) or "{}")
            except ValueError:
                return {}
        bg(read, self.show)

    def show(self, outs):
        for g in self.groups:
            self.page.remove(g)
        self.groups = []
        for name, o in sorted((outs or {}).items()):
            self.groups.append(self.output_group(name, o))
        for g in self.groups:
            self.page.add(g)
        if self.night.get_parent():
            self.page.remove(self.night)
        self.page.add(self.night)

    def output_group(self, name, o):
        label = " ".join(x for x in (o.get("make"), o.get("model")) if x and x != "Unknown") or name
        g = Adw.PreferencesGroup(title=label, description=f"{name}" + (f" · {o['physical_size'][0] // 10}×{o['physical_size'][1] // 10} cm" if o.get("physical_size") else ""))
        modes = o.get("modes") or []
        cur = o.get("current_mode")
        logical = o.get("logical") or {}
        scale = logical.get("scale", 1.0)
        # Larger text <-> more space: the scales niri draws crisply on this panel
        sizes = [(1.0, "Default"), (1.25, "Larger"), (1.5, "Larger still"), (2.0, "Largest")]
        sr = Adw.ActionRow(title="Size", subtitle="Larger text and controls, or more space")
        tg = toggle_group([(f"{s:g}", lbl) for s, lbl in sizes], f"{scale:g}" if any(abs(s - scale) < .01 for s, _ in sizes) else "1", lambda n: self.apply(name, scale=float(n)))
        sr.add_suffix(tg)
        g.add(sr)
        labels, keys = [], []
        for m in modes:
            hz = m["refresh_rate"] / 1000
            labels.append(f"{m['width']} × {m['height']} · {hz:.0f} Hz")
            keys.append(f"{m['width']}x{m['height']}@{hz:.3f}")
        if labels:
            cr = Adw.ComboRow(title="Resolution and refresh rate", model=Gtk.StringList.new(labels))
            if cur is not None and cur < len(labels):
                cr.set_selected(cur)
            cr.connect("notify::selected", lambda w, _p: self.apply(name, mode=keys[w.get_selected()]))
            g.add(cr)
        return g

    def apply(self, name, **kw):
        d = read_json(DISPLAY_JSON, {})
        before_json = json.dumps(d)
        before_kdl = DISPLAY_KDL.read_text() if DISPLAY_KDL.exists() else None
        d.setdefault(name, {}).update(kw)
        text = display_kdl(d)
        ok, err = write_niri("display.kdl", text)
        if not ok:
            self.toast(f"niri refused it: {err}")
            return
        atomic_write(DISPLAY_JSON, json.dumps(d, indent=2) + "\n")
        self.confirm(before_json, before_kdl)

    def confirm(self, before_json, before_kdl):
        """Like a Mac: keep the new look, or go back by itself in 15 s (a blank screen can't click)."""
        left = {"n": 15}
        dlg = Adw.AlertDialog(heading="Keep these display settings?", body="Going back in 15 seconds.")
        dlg.add_response("revert", "Go back")
        dlg.add_response("keep", "Keep")
        dlg.set_response_appearance("keep", Adw.ResponseAppearance.SUGGESTED)
        dlg.set_default_response("keep")
        dlg.set_close_response("revert")

        def revert():
            atomic_write(DISPLAY_JSON, before_json + "\n")
            if before_kdl is None:
                DISPLAY_KDL.unlink(missing_ok=True)
            else:
                atomic_write(DISPLAY_KDL, before_kdl)
            GLib.timeout_add(600, lambda: (self.refresh(), False)[1])

        def tick():
            left["n"] -= 1
            if left["n"] <= 0:
                dlg.force_close()
                return False
            dlg.set_body(f"Going back in {left['n']} seconds.")
            return True
        tid = GLib.timeout_add(1000, tick)

        def resp(_d, r):
            if left["n"] > 0:
                GLib.source_remove(tid)
            if r != "keep":
                revert()
            else:
                GLib.timeout_add(300, lambda: (self.refresh(), False)[1])
        dlg.connect("response", resp)
        dlg.present(self.win)


# -- Battery ------------------------------------------------------------------

class Battery(Pane):
    id, title, icon, color, group = "battery", "Battery", "battery-good-symbolic", "green", 1
    keywords = "power energy mode saver performance balanced health charge cycles"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        self.hero = Adw.ActionRow(title="Battery")
        self.hero.add_prefix(tile("battery-good-symbolic", "green", 32))
        self.pct = Gtk.Label(css_classes=["big-number"])
        self.hero.add_suffix(self.pct)
        g.add(self.hero)
        self.level = Gtk.LevelBar(min_value=0, max_value=100, margin_start=14, margin_end=14, margin_top=4, margin_bottom=12)
        lr = Adw.PreferencesRow(activatable=False)
        lr.set_child(self.level)
        g.add(lr)
        p.add(g)
        m = Adw.PreferencesGroup(title="Energy mode", description="High Power is faster and louder; Low Power lasts longer.")
        mr = Adw.ActionRow(title="Mode")
        self.mode_row = mr
        m.add(mr)
        p.add(m)
        self.health = Adw.PreferencesGroup(title="Health")
        self.rows = {k: info_row(k) for k in ("Condition", "Maximum capacity", "Charge cycles", "Charging")}
        for r in self.rows.values():
            self.health.add(r)
        p.add(self.health)
        self.mode_tg = None
        self.refresh()
        return p

    def shown(self):
        if self.widget:
            self.refresh()

    @staticmethod
    def read():
        bat = next((ln.strip() for ln in out(["upower", "-e"]).splitlines() if "battery_BAT" in ln), "")
        info = out(["upower", "-i", bat]) if bat else ""

        def f(key):
            m = re.search(rf"^\s*{key}:\s*(.+)$", info, re.M)
            return m.group(1).strip() if m else ""
        return {"pct": f("percentage"), "state": f("state"), "full": f("energy-full"), "design": f("energy-full-design"),
                "cycles": f("charge-cycles"), "to_empty": f("time to empty"), "to_full": f("time to full"),
                "profile": out(["powerprofilesctl", "get"], 3), "profiles": out(["powerprofilesctl", "list"], 3)}

    def refresh(self):
        bg(self.read, self.show)

    def show(self, r):
        if not r or not r["pct"]:
            self.hero.set_subtitle("No battery")
            self.health.set_visible(False)
        else:
            n = float(r["pct"].rstrip("%").replace(",", "."))
            self.pct.set_label(f"{n:.0f} %")
            self.level.set_value(n)
            st = r["state"]
            sub = {"charging": "Charging", "discharging": "On battery", "fully-charged": "Fully charged", "pending-charge": "Plugged in, not charging"}.get(st, st.capitalize())
            if st == "discharging" and r["to_empty"]:
                sub += f" · {r['to_empty']} left"
            elif st == "charging" and r["to_full"]:
                sub += f" · full in {r['to_full']}"
            self.hero.set_subtitle(sub)
            try:
                cap = float(r["full"].split()[0].replace(",", ".")) / float(r["design"].split()[0].replace(",", ".")) * 100
            except (ValueError, IndexError, ZeroDivisionError):
                cap = 0
            self.rows["Condition"].value.set_label("Normal" if cap >= 80 else "Service recommended" if cap else "—")
            self.rows["Maximum capacity"].value.set_label(f"{cap:.0f} %" if cap else "—")
            self.rows["Charge cycles"].value.set_label(r["cycles"] if r["cycles"] and r["cycles"] != "0" else "not reported")
            self.rows["Charging"].value.set_label(sub.split(" · ")[0])
        if self.mode_tg is None and r and r["profile"]:
            opts = [(n, lbl) for n, lbl in (("power-saver", "Low Power"), ("balanced", "Automatic"), ("performance", "High Power")) if n in r["profiles"]]
            self.mode_tg = toggle_group(opts, r["profile"], lambda n: spawn(["powerprofilesctl", "set", n]))
            self.mode_row.add_suffix(self.mode_tg)


# -- Keyboard ---------------------------------------------------------------------

def xkb_layouts():
    """[(code, description)] from the system's xkb list."""
    res = []
    try:
        lines = Path("/usr/share/X11/xkb/rules/evdev.lst").read_text().splitlines()
    except OSError:
        return [("us", "English (US)")]
    on = False
    for ln in lines:
        if ln.startswith("! layout"):
            on = True
            continue
        if ln.startswith("!"):
            on = False
        if on and ln.strip():
            code, _, desc = ln.strip().partition(" ")
            res.append((code, desc.strip()))
    return res


class InputPane(Pane):
    def setting(self):
        return read_json(INPUT_JSON, INPUT_DEFAULTS)

    def put(self, **kw):
        s = self.setting()
        s.update(kw)
        ok, err = write_niri("input.kdl", input_kdl(s))
        if not ok:
            self.toast(f"niri refused it: {err}")
            return False
        atomic_write(INPUT_JSON, json.dumps(s, indent=2) + "\n")
        return True


class Keyboard(InputPane):
    id, title, icon, color, group = "keyboard", "Keyboard", "input-keyboard-symbolic", "gray", 2
    keywords = "repeat delay rate layout language input source caps lock keyd typing"

    def build(self):
        s = self.setting()
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup(title="Typing")
        # macOS's two sliders. The rate is keys per second; the delay in ms, shown short to long.
        g.add(scale_row("Key repeat rate", "", 10, 80, s["repeat_rate"], lambda v: self.put(repeat_rate=int(v)), left="Slow", right="Fast"))
        g.add(scale_row("Delay until repeat", "", 150, 700, s["repeat_delay"], lambda v: self.put(repeat_delay=int(v)), left="Short", right="Long", step=10))
        try_it = Adw.EntryRow(title="Type here to try it")
        g.add(try_it)
        p.add(g)
        self.lay = Adw.PreferencesGroup(title="Input sources", description="With more than one, Ctrl+Space switches between them, as on a Mac.")
        add = Gtk.Button(icon_name="list-add-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Add a layout")
        add.connect("clicked", lambda *_: self.add_layout())
        self.lay.set_header_suffix(add)
        p.add(self.lay)
        self.lay_rows = []
        self.all_layouts = dict(xkb_layouts())
        self.show_layouts()
        k = Adw.PreferencesGroup(title="Modifier keys")
        k.add(info_row("Caps Lock", "Control when held, Escape when tapped"))
        k.add(info_row("Right Alt + H J K L", "Arrow keys"))
        k.add(Adw.ActionRow(title="These come from keyd (keyd/default.conf), for every session and the console."))
        p.add(k)
        sc = Adw.PreferencesGroup()
        sc.add(link_row("Keyboard shortcuts…", "Every key combination, searchable", lambda: self.win.show_pane("shortcuts"), "go-next-symbolic"))
        p.add(sc)
        return p

    def show_layouts(self):
        for r in self.lay_rows:
            self.lay.remove(r)
        self.lay_rows = []
        lays = self.setting()["layouts"]
        for code in lays:
            r = Adw.ActionRow(title=self.all_layouts.get(code, code), subtitle=code)
            if len(lays) > 1:
                b = Gtk.Button(icon_name="user-trash-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Remove")
                b.connect("clicked", lambda _b, c=code: self.remove_layout(c))
                r.add_suffix(b)
            self.lay.add(r)
            self.lay_rows.append(r)

    def remove_layout(self, code):
        lays = [x for x in self.setting()["layouts"] if x != code]
        if self.put(layouts=lays or ["us"]):
            self.show_layouts()

    def add_layout(self):
        items = sorted(self.all_layouts.items(), key=lambda kv: kv[1])
        dlg = Adw.AlertDialog(heading="Add an input source")
        combo = Adw.ComboRow(title="Layout", model=Gtk.StringList.new([f"{d} ({c})" for c, d in items]), enable_search=True)
        lb = Gtk.ListBox(css_classes=["boxed-list"])
        lb.append(combo)
        dlg.set_extra_child(lb)
        dlg.add_response("cancel", "Cancel")
        dlg.add_response("add", "Add")
        dlg.set_response_appearance("add", Adw.ResponseAppearance.SUGGESTED)

        def resp(_d, r):
            if r == "add":
                code = items[combo.get_selected()][0]
                lays = self.setting()["layouts"]
                if code not in lays and self.put(layouts=lays + [code]):
                    self.show_layouts()
        dlg.connect("response", resp)
        dlg.present(self.win)


class Trackpad(InputPane):
    id, title, icon, color, group = "trackpad", "Trackpad & Mouse", "input-touchpad-symbolic", "gray", 2
    keywords = "touchpad mouse tap click natural scrolling speed tracking pointer acceleration"

    def build(self):
        s = self.setting()
        p = Adw.PreferencesPage()
        t = Adw.PreferencesGroup(title="Trackpad")
        t.add(scale_row("Tracking speed", "", -1, 1, s["tp_speed"], lambda v: self.put(tp_speed=round(v, 2)), left="Slow", right="Fast", digits=2, step=0.05, marks=(0,)))
        t.add(switch_row("Tap to click", "Tap with one finger", s["tap"], lambda on: self.put(tap=on)))
        sc = Adw.ActionRow(title="Secondary click")
        sc.add_suffix(toggle_group([("1", "Two fingers"), ("0", "Bottom-right corner")], "1" if s["clickfinger"] else "0", lambda n: self.put(clickfinger=n == "1")))
        t.add(sc)
        t.add(switch_row("Natural scrolling", "Content follows your fingers", s["natural"], lambda on: self.put(natural=on)))
        t.add(scale_row("Scrolling speed", "", 0.3, 2.0, s["scroll_factor"], lambda v: self.put(scroll_factor=round(v, 2)), left="Slow", right="Fast", digits=2, step=0.05, marks=(1.0,)))
        t.add(switch_row("Ignore the trackpad while typing", "", s["dwt"], lambda on: self.put(dwt=on)))
        p.add(t)
        m = Adw.PreferencesGroup(title="Mouse")
        m.add(scale_row("Tracking speed", "", -1, 1, s["mouse_speed"], lambda v: self.put(mouse_speed=round(v, 2)), left="Slow", right="Fast", digits=2, step=0.05, marks=(0,)))
        m.add(switch_row("Natural scrolling", "The wheel moves the content, like the trackpad", s["mouse_natural"], lambda on: self.put(mouse_natural=on)))
        m.add(switch_row("Pointer acceleration", "Off: the pointer moves exactly as far as the mouse (for games and drawing)", not s["mouse_flat"], lambda on: self.put(mouse_flat=not on)))
        p.add(m)
        g = Adw.PreferencesGroup(title="Gestures")
        for a, b in (("Three fingers left or right", "Move between columns"), ("Three fingers up or down", "Move between workspaces"), ("Four fingers up", "Overview")):
            g.add(info_row(a, b))
        p.add(g)
        return p
