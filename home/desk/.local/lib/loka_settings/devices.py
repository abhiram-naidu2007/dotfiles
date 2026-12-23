"""Displays, Battery, Keyboard and Trackpad."""
import json
import re
from pathlib import Path

from gi.repository import Adw, GLib, Gtk

from .base import (
    atomic_write, bg, Choice, DISPLAY_JSON, DISPLAY_KDL, display_kdl, idle_read, idle_set, info_row, INPUT_DEFAULTS,
    INPUT_JSON, input_kdl, link_row, out, Pane, read_file, read_json, run, scale_row, shell_cfg, shell_set,
    spawn, switch_row, tile, toggle_group, write_niri,
)


# -- Displays --------------------------------------------------------------

TURNS = [("normal", "Standard"), ("90", "Turned left"), ("180", "Upside down"), ("270", "Turned right"),
         ("flipped", "Mirrored"), ("flipped-90", "Mirrored, turned left"), ("flipped-180", "Mirrored, upside down"), ("flipped-270", "Mirrored, turned right")]
TURN_OF = {"Normal": "normal", "_90": "90", "_180": "180", "_270": "270", "Flipped": "flipped", "Flipped90": "flipped-90", "Flipped180": "flipped-180", "Flipped270": "flipped-270"}
SIDES = [("right", "Right of"), ("left", "Left of"), ("above", "Above"), ("below", "Below")]


def backlight():
    return next(iter(sorted(Path("/sys/class/backlight").glob("*/brightness"))), None)


def beside(side, main, other):
    return {"right": (main["width"], 0), "left": (-other["width"], 0), "above": (0, -other["height"]), "below": (0, main["height"])}[side]


def side_of(main, other):
    dx, dy = other["x"] - main["x"], other["y"] - main["y"]
    if dx >= main["width"]:
        return "right"
    if dx <= -other["width"]:
        return "left"
    return "above" if dy < 0 else "below"


class Displays(Pane):
    id, title, icon, color, group = "displays", "Displays", "video-display-symbolic", "blue", 1
    keywords = "screen resolution refresh rate hz scale size text larger night shift light warm monitor brightness rotate rotation orientation arrange position vrr variable external projector turn off"

    def build(self):
        self.page = Adw.PreferencesPage()
        self.outs = []
        self.groups = []
        self.data = {}
        self.bright = Adw.PreferencesGroup()
        b = backlight()
        if b:
            top = int(read_file(b.parent / "max_brightness", "1"))
            row = scale_row("Brightness", "", 1, 100, int(read_file(b, "0")) / top * 100, lambda v: self.set_brightness(b.parent.name, int(top * v / 100)), delay=40)
            row.add_prefix(tile("display-brightness-symbolic", "blue", 32))
            self.bright.add(row)
            self.page.add(self.bright)
            self.bright_row, self.bright_file, self.bright_top = row, b, top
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

    @staticmethod
    def set_brightness(name, value):
        spawn(["busctl", "call", "org.freedesktop.login1", "/org/freedesktop/login1/session/auto",
               "org.freedesktop.login1.Session", "SetBrightness", "ssu", "backlight", name, str(max(1, value))])

    def shown(self):
        if self.widget and backlight():
            self.bright_row.quiet(int(read_file(self.bright_file, "0")) / self.bright_top * 100)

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
        self.data = outs or {}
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
        on = [n for n, x in self.data.items() if x.get("logical")]
        if len(self.data) > 1:
            sw = switch_row("Use this display", "", bool(logical), lambda v: self.apply(name, off=not v))
            sw.set_sensitive(not logical or len(on) > 1)
            g.add(sw)
        if not logical:
            return g
        sizes = [(x, f"{x * 100:g} %") for x in (0.75, 1.0, 1.1, 1.25, 1.33, 1.5, 1.75, 2.0, 2.5, 3.0)]
        if not any(abs(s - scale) < .01 for s, _ in sizes):
            sizes = sorted([*sizes, (scale, f"{scale * 100:.0f} %")])
        g.add(Choice("Size", "Larger text and controls, or more space", sizes, min((s for s, _ in sizes), key=lambda s: abs(s - scale)), lambda s: self.apply(name, scale=s)))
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
        g.add(Choice("Rotation", "", TURNS, TURN_OF.get(logical.get("transform"), "normal"), lambda t: self.apply(name, transform=t)))
        if o.get("vrr_supported"):
            vrr = read_json(DISPLAY_JSON, {}).get(name, {}).get("vrr", "auto")
            g.add(Choice("Variable refresh rate", "Smoother games and video", [("auto", "When an app asks"), ("on", "Always"), ("off", "Never")], vrr, lambda v: self.apply(name, vrr=v)))
        main = self.main_output()
        if name != main and self.data.get(main, {}).get("logical"):
            ref = self.data[main]["logical"]
            g.add(Choice("Position", f"Where this screen stands, seen from {main}", [(k, f"{lbl} {main}") for k, lbl in SIDES], side_of(ref, logical), lambda s: self.place(name, main, s)))
        return g

    def main_output(self):
        names = sorted(n for n, x in self.data.items() if x.get("logical"))
        return next((n for n in names if n.startswith("eDP")), names[0] if names else "")

    def place(self, name, main, side):
        pos = beside(side, self.data[main]["logical"], self.data[name]["logical"])
        self.apply(name, also={main: {"pos": [0, 0]}}, pos=list(pos))

    def seed(self, d, name):
        now = (self.data.get(name) or {}).get("logical")
        entry = d.setdefault(name, {})
        if now:
            entry.setdefault("scale", now["scale"])
        return entry

    def apply(self, name, also=None, **kw):
        d = read_json(DISPLAY_JSON, {})
        before_json = json.dumps(d)
        before_kdl = DISPLAY_KDL.read_text() if DISPLAY_KDL.exists() else None
        self.seed(d, name).update(kw)
        for other, vals in (also or {}).items():
            self.seed(d, other).update(vals)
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

SLEEP_CHOICES = [(0, "Never"), (300, "5 minutes"), (600, "10 minutes"), (900, "15 minutes"), (1800, "30 minutes"), (3600, "1 hour"), (7200, "2 hours")]
LID_CHOICES = [("suspend", "Sleep"), ("lock", "Lock the screen"), ("ignore", "Do nothing")]
LID_SCRIPT = """set -e
for v in "$1" "$2"; do case $v in suspend|lock|ignore) ;; *) exit 2 ;; esac; done
mkdir -p /etc/systemd/logind.conf.d
printf '[Login]\\nHandleLidSwitch=%s\\nHandleLidSwitchExternalPower=%s\\n' "$1" "$2" > /etc/systemd/logind.conf.d/60-loka-lid.conf
systemctl reload systemd-logind"""


def lid_read():
    if not list(Path("/proc/acpi/button/lid").glob("*")):
        return None
    vals = []
    for prop in ("HandleLidSwitch", "HandleLidSwitchExternalPower"):
        m = re.search(r'"([^"]*)"', out(["busctl", "get-property", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", prop], 4))
        vals.append(m.group(1) if m else "")
    first = vals[0] or "suspend"
    return first, vals[1] or first


class Battery(Pane):
    id, title, icon, color, group = "battery", "Battery", "battery-good-symbolic", "green", 1
    keywords = "power energy mode saver performance balanced health charge cycles sleep suspend lid close idle"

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
        idle = idle_read()
        sl = Adw.PreferencesGroup(title="Sleep")
        for key, title in (("SLEEP_BATTERY", "On battery, sleep when inactive for"), ("SLEEP_AC", "Plugged in, sleep when inactive for")):
            opts = list(SLEEP_CHOICES) + ([(idle[key], f"{idle[key] // 60} minutes")] if idle[key] not in dict(SLEEP_CHOICES) else [])
            sl.add(Choice(title, "", opts, idle[key], lambda v, k=key: idle_set(**{k: v})))
        self.lid = Choice("When the lid closes, on battery", "", LID_CHOICES, None, lambda _v: self.set_lid())
        self.lid_ac = Choice("When the lid closes, plugged in", "", LID_CHOICES, None, lambda _v: self.set_lid())
        self.lid.set_visible(False)
        self.lid_ac.set_visible(False)
        sl.add(self.lid)
        sl.add(self.lid_ac)
        p.add(sl)
        self.health = Adw.PreferencesGroup(title="Health")
        self.rows = {k: info_row(k) for k in ("Condition", "Maximum capacity", "Charge cycles", "Charging")}
        for r in self.rows.values():
            self.health.add(r)
        p.add(self.health)
        self.mode_tg = None
        self.refresh()
        bg(lid_read, self.show_lid)
        return p

    def show_lid(self, r):
        if not r:
            return
        for row, now in zip((self.lid, self.lid_ac), r):
            row.fill(LID_CHOICES, now)
            row.set_visible(True)

    def set_lid(self):
        a, b = (row.keys[row.get_selected()] if row.get_selected() < len(row.keys) else "suspend" for row in (self.lid, self.lid_ac))

        def done(r):
            if not (r and r[0]):
                self.toast("The lid setting did not change")
            bg(lid_read, self.show_lid)
        bg(lambda: run(["pkexec", "sh", "-c", LID_SCRIPT, "sh", a, b], 120), done)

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
            self.health.set_visible(True)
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
    part = ""
    for ln in lines:
        if ln.startswith("!"):
            part = ln[1:].strip()
            continue
        code, _, desc = ln.strip().partition(" ")
        if part == "layout" and code:
            res.append((code, desc.strip()))
        elif part == "variant" and code:
            lay, _, name = desc.strip().partition(": ")
            res.append((f"{lay}({code})", name))
    return res


COMPOSE = [("", "Off"), ("compose:menu", "Menu"), ("compose:rctrl", "Right Ctrl"), ("compose:rwin", "Right Super"), ("compose:ins", "Insert"), ("compose:prsc", "Print Screen"), ("compose:sclk", "Scroll Lock")]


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
    keywords = "repeat delay rate layout language input source caps lock keyd typing num lock numlock compose accents special characters variant dvorak colemak"

    def build(self):
        s = self.setting()
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup(title="Typing")
        # macOS's two sliders. The rate is keys per second; the delay in ms, shown short to long.
        g.add(scale_row("Key repeat rate", "", 10, 80, s["repeat_rate"], lambda v: self.put(repeat_rate=int(v)), left="Slow", right="Fast"))
        g.add(scale_row("Delay until repeat", "", 150, 700, s["repeat_delay"], lambda v: self.put(repeat_delay=int(v)), left="Short", right="Long", step=10))
        g.add(switch_row("Num Lock on at login", "", s["numlock"], lambda on: self.put(numlock=on)))
        try_it = Adw.EntryRow(title="Type here to try it")
        g.add(try_it)
        p.add(g)
        self.lay = Adw.PreferencesGroup(title="Input sources", description="With more than one, Super+Ctrl+Space switches between them.")
        add = Gtk.Button(icon_name="list-add-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Add a layout")
        add.connect("clicked", lambda *_: self.add_layout())
        self.lay.set_header_suffix(add)
        p.add(self.lay)
        self.lay_rows = []
        self.all_layouts = dict(xkb_layouts())
        self.show_layouts()
        k = Adw.PreferencesGroup(title="Modifier keys")
        comp = next((o for o in s["options"] if o.startswith("compose:")), "")
        k.add(Choice("Compose key", "Press it, then two keys, for é, ñ, €, ₹ and more", COMPOSE, comp, self.set_compose))
        k.add(info_row("Caps Lock", "Control when held, Escape when tapped"))
        k.add(info_row("Right Alt + H J K L", "Arrow keys"))
        k.add(Adw.ActionRow(title="These come from keyd (keyd/default.conf), for every session and the console."))
        p.add(k)
        sc = Adw.PreferencesGroup()
        sc.add(link_row("Keyboard shortcuts…", "Every key combination, searchable", lambda: self.win.show_pane("shortcuts"), "go-next-symbolic"))
        p.add(sc)
        return p

    def set_compose(self, opt):
        rest = [o for o in self.setting()["options"] if not o.startswith("compose:")]
        self.put(options=rest + ([opt] if opt else []))

    def show_layouts(self):
        for r in self.lay_rows:
            self.lay.remove(r)
        self.lay_rows = []
        lays = self.setting()["layouts"]
        for code in lays:
            r = Adw.ActionRow(title=self.all_layouts.get(code, code), subtitle=code)
            if code != lays[0]:
                up = Gtk.Button(icon_name="go-up-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Move up")
                up.connect("clicked", lambda _b, c=code: self.raise_layout(c))
                r.add_suffix(up)
            if len(lays) > 1:
                b = Gtk.Button(icon_name="user-trash-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Remove")
                b.connect("clicked", lambda _b, c=code: self.remove_layout(c))
                r.add_suffix(b)
            self.lay.add(r)
            self.lay_rows.append(r)

    def raise_layout(self, code):
        lays = list(self.setting()["layouts"])
        i = lays.index(code)
        lays[i - 1], lays[i] = lays[i], lays[i - 1]
        if self.put(layouts=lays):
            self.show_layouts()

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
                if len(lays) >= 4:
                    self.toast("Four layouts is the most the keyboard system takes")
                elif code not in lays and self.put(layouts=lays + [code]):
                    self.show_layouts()
        dlg.connect("response", resp)
        dlg.present(self.win)


class Trackpad(InputPane):
    id, title, icon, color, group = "trackpad", "Trackpad & Mouse", "input-touchpad-symbolic", "gray", 2
    keywords = "touchpad mouse tap click natural scrolling speed tracking pointer acceleration left handed drag lock edge middle button wheel disable"

    def build(self):
        s = self.setting()
        p = Adw.PreferencesPage()
        t = Adw.PreferencesGroup(title="Trackpad")
        t.add(switch_row("Use the trackpad", "", s["tp_on"], lambda on: self.put(tp_on=on)))
        t.add(switch_row("Turn off while a mouse is connected", "", s["tp_off_mouse"], lambda on: self.put(tp_off_mouse=on)))
        t.add(scale_row("Tracking speed", "", -1, 1, s["tp_speed"], lambda v: self.put(tp_speed=round(v, 2)), left="Slow", right="Fast", digits=2, step=0.05, marks=(0,)))
        t.add(switch_row("Tap to click", "Tap with one finger", s["tap"], lambda on: self.put(tap=on)))
        sc = Adw.ActionRow(title="Secondary click")
        sc.add_suffix(toggle_group([("1", "Two fingers"), ("0", "Bottom-right corner")], "1" if s["clickfinger"] else "0", lambda n: self.put(clickfinger=n == "1")))
        t.add(sc)
        t.add(switch_row("Natural scrolling", "Content follows your fingers", s["natural"], lambda on: self.put(natural=on)))
        t.add(scale_row("Scrolling speed", "", 0.3, 2.0, s["scroll_factor"], lambda v: self.put(scroll_factor=round(v, 2)), left="Slow", right="Fast", digits=2, step=0.05, marks=(1.0,)))
        sm = Adw.ActionRow(title="Scroll with")
        sm.add_suffix(toggle_group([("0", "Two fingers"), ("1", "The right edge")], "1" if s["tp_edge"] else "0", lambda n: self.put(tp_edge=n == "1")))
        t.add(sm)
        t.add(switch_row("Tap and drag", "Tap, then touch again and move", s["drag"], lambda on: self.put(drag=on)))
        t.add(switch_row("Drag lock", "A drag survives lifting the finger for a moment", s["drag_lock"], lambda on: self.put(drag_lock=on)))
        t.add(switch_row("Pointer acceleration", "", not s["tp_flat"], lambda on: self.put(tp_flat=not on)))
        t.add(switch_row("Left-handed", "Swap the left and right click", s["tp_left"], lambda on: self.put(tp_left=on)))
        t.add(switch_row("Ignore the trackpad while typing", "", s["dwt"], lambda on: self.put(dwt=on)))
        p.add(t)
        m = Adw.PreferencesGroup(title="Mouse")
        m.add(scale_row("Tracking speed", "", -1, 1, s["mouse_speed"], lambda v: self.put(mouse_speed=round(v, 2)), left="Slow", right="Fast", digits=2, step=0.05, marks=(0,)))
        m.add(switch_row("Natural scrolling", "The wheel moves the content, like the trackpad", s["mouse_natural"], lambda on: self.put(mouse_natural=on)))
        m.add(switch_row("Pointer acceleration", "Off: the pointer moves exactly as far as the mouse (for games and drawing)", not s["mouse_flat"], lambda on: self.put(mouse_flat=not on)))
        m.add(scale_row("Wheel speed", "", 0.3, 3.0, s["mouse_scroll"], lambda v: self.put(mouse_scroll=round(v, 2)), left="Slow", right="Fast", digits=2, step=0.05, marks=(1.0,)))
        m.add(switch_row("Left-handed", "Swap the left and right button", s["mouse_left"], lambda on: self.put(mouse_left=on)))
        m.add(switch_row("Middle click with both buttons", "For a mouse without a middle button", s["mouse_middle"], lambda on: self.put(mouse_middle=on)))
        p.add(m)
        g = Adw.PreferencesGroup(title="Gestures")
        for a, b in (("Three fingers left or right", "Move between columns"), ("Three fingers up or down", "Move between workspaces"), ("Four fingers up or down", "Overview")):
            g.add(info_row(a, b))
        p.add(g)
        return p
