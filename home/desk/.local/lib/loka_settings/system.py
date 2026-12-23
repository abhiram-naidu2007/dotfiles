"""Shortcuts, Date & Time, Storage and About."""
import json
import os
import re
import shutil
import socket
import time
from pathlib import Path

from gi.repository import Adw, GLib, Gtk

from .base import (
    bg, HOME, human, info_row, link_row, NIRI_CONFIG, out, Pane, read_file, run, shell_cfg,
    shell_set, switch_row, tile,
)


# -- Shortcuts --------------------------------------------------------------------

def niri_binds():
    """[(keys, what, section)] from niri's config, with the comment above each bind."""
    try:
        text = NIRI_CONFIG.resolve().read_text()
    except OSError:
        return []
    res, section, depth, inside = [], "", 0, False
    for line in text.splitlines():
        s = line.strip()
        if not inside:
            if re.match(r"^binds\s*\{", s):
                inside, depth = True, 1
            continue
        if s.startswith("//"):
            c = s.lstrip("/ ").strip()
            if c and (line.startswith("    //") and not line.startswith("        ")):
                head = c.split(":", 1)[0].strip()
                if 0 < len(head) < 30 and not head.startswith(("rofi's", "stack ", "take ", "sound,")):
                    section = head
                elif c.startswith("sound, brightness"):
                    section = "media"
                elif c.startswith("screenshots:"):
                    section = "screenshots"
            continue
        depth += s.count("{") - s.count("}")
        if depth <= 0:
            inside = False
            continue
        m = re.match(r"^([A-Za-z0-9_+]+)\s*((?:[a-z-]+=\S+\s*)*)\{\s*(.*?)\s*\}?\s*$", s)
        if not m:
            continue
        keys, props, action = m.groups()
        title = re.search(r'hotkey-overlay-title="([^"]*)"', props or "")
        what = title.group(1) if title else describe_action(action.rstrip(";} "))
        res.append((keys, what, section))
    return res


def describe_action(a):
    """niri's action in plain words: spawn "ghostty" -> Open Ghostty, focus-column-left -> Focus column left."""
    same_app = 'filter="app-id"' in a
    a = re.sub(r'\s[a-z-]+="[^"]*"', "", a)  # drop properties such as filter="app-id"
    if same_app:
        return describe_action(a) + " of the same app"
    m = re.match(r'spawn(?:-sh)?\s+"([^"]+)"(.*)', a)
    if m:
        words = m.group(1).split() + re.findall(r'"([^"]+)"', m.group(2))
        base = os.path.basename(words[0]).removesuffix(".sh")
        rest = [w for w in words[1:] if not w.startswith("-")]
        if base == "loka-key" and rest:
            base, rest = rest[0], rest[1:]
        elif base.startswith("loka-"):
            base = base.removeprefix("loka-")
        what = " ".join([base.replace("-", " ")] + [os.path.basename(w).replace("-", " ") for w in rest[:2]])
        return "Open " + what[:1].upper() + what[1:]
    words = a.split()
    if not words:
        return ""
    name = words[0].replace("-", " ")
    arg = " ".join(words[1:]).replace('"', "")
    return (name[:1].upper() + name[1:] + (f" {arg}" if arg else "")).strip()


def accel(keys):
    mods = {"Mod": "<Super>", "Super": "<Super>", "Ctrl": "<Control>", "Control": "<Control>", "Alt": "<Alt>", "Shift": "<Shift>"}
    parts = keys.split("+")
    acc = "".join(mods.get(p, "") for p in parts[:-1])
    key = parts[-1]
    for k in (key, key.lower()):
        if Gtk.accelerator_parse(acc + k)[0]:
            return acc + k
    return ""


class Shortcuts(Pane):
    id, title, icon, color, group = "shortcuts", "Keyboard Shortcuts", "preferences-desktop-keyboard-shortcuts-symbolic", "gray", 2
    keywords = "keys hotkeys bindings combination launcher window workspace"

    def build(self):
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        self.search = Gtk.SearchEntry(placeholder_text="Search shortcuts", margin_start=24, margin_end=24, margin_top=12, margin_bottom=6)
        clamp = Adw.Clamp(maximum_size=720, child=self.search)
        box.append(clamp)
        self.page = Adw.PreferencesPage(vexpand=True)
        box.append(self.page)
        self.rows = []
        self.groups = []
        binds = niri_binds()
        sections = {}
        for keys, what, sec in binds:
            sections.setdefault(sec or "general", []).append((keys, what))
        for sec, items in sections.items():
            g = Adw.PreferencesGroup(title=sec[:1].upper() + sec[1:])
            for keys, what in items:
                r = Adw.ActionRow(title=what or keys)
                acc = accel(keys)
                if acc and hasattr(Adw, "ShortcutLabel"):
                    lab = Adw.ShortcutLabel(accelerator=acc, valign=Gtk.Align.CENTER)
                else:
                    lab = Gtk.Label(label=keys.replace("Mod", "Super").replace("+", " + "), css_classes=["dim-label", "keycaps"])
                r.add_suffix(lab)
                r.search_text = f"{what} {keys}".lower()
                g.add(r)
                self.rows.append((r, g))
            self.page.add(g)
            self.groups.append(g)
        if not binds:
            g = Adw.PreferencesGroup(description="No niri config found.")
            self.page.add(g)
        self.search.connect("search-changed", self.filter)
        return box

    def filter(self, e):
        q = e.get_text().lower().strip()
        shown = {}
        for r, g in self.rows:
            v = not q or all(w in r.search_text for w in q.split())
            r.set_visible(v)
            shown[g] = shown.get(g, False) or v
        for g, v in shown.items():
            g.set_visible(v)


# -- Date & Time ----------------------------------------------------------------------

class DateTime(Pane):
    id, title, icon, color, group = "datetime", "Date & Language", "preferences-system-time-symbolic", "gray", 4
    keywords = "clock 24 hour seconds time zone timezone ntp automatic language region locale formats"

    def build(self):
        c = shell_cfg()
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup(title="Clock")
        self.now = Adw.ActionRow(title="")
        self.now.add_prefix(tile(self.icon, self.color, 32))
        g.add(self.now)
        g.add(switch_row("24-hour time", "", c["clock24"], lambda on: shell_set(clock24=on)))
        g.add(switch_row("Show seconds", "In the menu bar", c["seconds"], lambda on: shell_set(seconds=on)))
        p.add(g)
        z = Adw.PreferencesGroup(title="Time zone")
        self.ntp = switch_row("Set time automatically", "From the internet", True, self.set_ntp)
        z.add(self.ntp)
        self.zone = Adw.ComboRow(title="Time zone", enable_search=True)
        z.add(self.zone)
        p.add(z)
        lg = Adw.PreferencesGroup(title="Language and region")
        lang = os.environ.get("LANG", "").split(".")[0]
        fmt = (os.environ.get("LC_TIME") or os.environ.get("LANG", "")).split(".")[0]
        lg.add(info_row("Language", lang))
        lg.add(info_row("Formats", fmt))
        if shutil.which("gnome-language-selector"):
            lg.add(link_row("Change language and formats…", "Takes effect at the next login", ["gnome-language-selector"]))
        p.add(lg)
        self.zones = []
        self.zh = None
        bg(lambda: (out(["timedatectl", "show"], 4), out(["timedatectl", "list-timezones"], 6)), self.show)
        GLib.timeout_add_seconds(1, self.tick)
        self.tick()
        return p

    def tick(self):
        t = time.localtime()
        c = shell_cfg()
        self.now.set_title(time.strftime("%A, %-d %B %Y", t))
        self.now.set_subtitle(time.strftime(("%H:%M" if c["clock24"] else "%-I:%M %p") + (":%S" if c["seconds"] else ""), t))
        return self.widget is None or self.widget.get_root() is not None

    def show(self, r):
        if not r:
            return
        info, zones = r
        d = dict(ln.split("=", 1) for ln in info.splitlines() if "=" in ln)
        self.show_ntp(d.get("NTP") == "yes")
        self.ntp.set_sensitive(d.get("CanNTP") != "no")
        self.zones = zones.splitlines()
        self.zone.set_model(Gtk.StringList.new([z.replace("_", " ") for z in self.zones]))
        cur = d.get("Timezone", "")
        if cur in self.zones:
            self.zone.set_selected(self.zones.index(cur))
        self.zh = self.zone.connect("notify::selected", self.set_zone)

    def show_ntp(self, on):
        self.ntp.handler_block(self.ntp.handler_id)
        self.ntp.set_active(on)
        self.ntp.handler_unblock(self.ntp.handler_id)

    def set_ntp(self, on):
        def done(r):
            if not (r and r[0]):
                self.show_ntp(not on)
                self.toast("The clock setting did not change")
        bg(lambda: run(["timedatectl", "set-ntp", "true" if on else "false"], 60), done)

    def set_zone(self, w, _p):
        z = self.zones[w.get_selected()]
        # timedatectl asks for the password itself (polkit) when it needs one
        bg(lambda: run(["timedatectl", "set-timezone", z], 60), lambda r: self.toast(f"Time zone: {z}" if r and r[0] else "The time zone did not change"))


# -- Storage ----------------------------------------------------------------------------

def du(path):
    ok, o = run(["nice", "du", "-sb", "--one-file-system", str(path)], 60)
    try:
        return int(o.split()[0])
    except (ValueError, IndexError):
        return 0


class Storage(Pane):
    id, title, icon, color, group = "storage", "Storage", "drive-harddisk-symbolic", "gray", 4
    keywords = "disk space free used trash cache clean"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        u = shutil.disk_usage("/")
        hero = Adw.ActionRow(title="This laptop", subtitle=f"{human(u.free)} free of {human(u.total)}")
        hero.add_prefix(tile(self.icon, self.color, 32))
        g.add(hero)
        lvl = Gtk.LevelBar(min_value=0, max_value=1, value=u.used / u.total, margin_start=14, margin_end=14, margin_top=4, margin_bottom=12)
        lvl.add_offset_value("low", 0.8)
        lvl.add_offset_value("high", 0.9)
        lr = Adw.PreferencesRow(activatable=False)
        lr.set_child(lvl)
        g.add(lr)
        p.add(g)
        c = Adw.PreferencesGroup(title="Recommendations")
        self.trash = Adw.ActionRow(title="Trash", subtitle="Measuring…")
        b = Gtk.Button(label="Empty…", valign=Gtk.Align.CENTER)
        b.connect("clicked", lambda *_: self.empty_trash())
        self.trash.add_suffix(b)
        c.add(self.trash)
        self.cache = Adw.ActionRow(title="Caches", subtitle="Measuring…")
        self.cache.add_suffix(Gtk.Label(label="Apps rebuild these by themselves", css_classes=["dim-label", "caption"]))
        c.add(self.cache)
        p.add(c)
        if shutil.which("baobab"):
            more = Adw.PreferencesGroup()
            more.add(link_row("See what takes the space…", "", ["baobab"]))
            p.add(more)
        self.measure()
        return p

    def measure(self):
        bg(lambda: (du(HOME / ".local/share/Trash"), du(HOME / ".cache")), self.show)

    def show(self, r):
        if not r:
            return
        t, c = r
        self.trash.set_subtitle(human(t) if t > 4096 else "Empty")
        self.cache.set_subtitle(human(c))

    def empty_trash(self):
        dlg = Adw.AlertDialog(heading="Empty the Trash?", body="The files in it are deleted for good. This cannot be undone.")
        dlg.add_response("cancel", "Cancel")
        dlg.add_response("empty", "Empty Trash")
        dlg.set_response_appearance("empty", Adw.ResponseAppearance.DESTRUCTIVE)
        dlg.connect("response", lambda _d, r: r == "empty" and bg(lambda: run(["gio", "trash", "--empty"], 120), lambda _r: self.measure()))
        dlg.present(self.win)


# -- About ----------------------------------------------------------------------------

class About(Pane):
    id, title, icon, color, group = "about", "About", "computer-symbolic", "gray", 4
    keywords = "system info hardware cpu chip memory graphics version kernel serial model os"

    def build(self):
        p = Adw.PreferencesPage()
        hero = Adw.PreferencesGroup()
        v = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6, margin_top=8, margin_bottom=18)
        img = Gtk.Image.new_from_icon_name("computer-symbolic")
        img.set_pixel_size(84)
        img.add_css_class("dim-label")
        v.append(img)
        self.name = Gtk.Label(css_classes=["hero-title"])
        self.model = Gtk.Label(css_classes=["hero-sub"])
        v.append(self.name)
        v.append(self.model)
        hero.add(v)
        p.add(hero)
        self.hw = Adw.PreferencesGroup(title="Hardware")
        self.sw = Adw.PreferencesGroup(title="Software")
        p.add(self.hw)
        p.add(self.sw)
        bg(self.read, self.show)
        return p

    @staticmethod
    def read():
        dmi = Path("/sys/class/dmi/id")
        vendor, product = read_file(dmi / "sys_vendor"), read_file(dmi / "product_name")
        cpu = re.search(r"model name\s*:\s*(.+)", read_file("/proc/cpuinfo"))
        cores = os.cpu_count() or 0
        mem = re.search(r"MemTotal:\s*(\d+)", read_file("/proc/meminfo"))
        gpus = []
        for ln in out(["lspci", "-mm"]).splitlines():
            f = re.findall(r'"([^"]*)"', ln)
            if len(f) >= 3 and re.match(r"VGA|3D|Display", f[0]):
                vendor_g = f[1].replace(" Corporation", "").replace("Advanced Micro Devices, Inc.", "AMD")
                name = re.search(r"\[(.+)\]", f[2])
                gpus.append(f"{vendor_g} {name.group(1) if name else f[2]}")
        osr = dict(re.findall(r'^(\w+)="?([^"\n]*)"?', read_file("/etc/os-release"), re.M))
        disk = shutil.disk_usage("/").total
        try:
            outs = json.loads(out(["niri", "msg", "--json", "outputs"], 3) or "{}")
        except ValueError:
            outs = {}
        disp = []
        for o in outs.values():
            m = (o.get("modes") or [{}])[o.get("current_mode") or 0] if o.get("modes") else {}
            ps = o.get("physical_size") or [0, 0]
            inch = (ps[0] ** 2 + ps[1] ** 2) ** .5 / 25.4 if ps[0] else 0
            disp.append(f"{inch:.1f}-inch {m.get('width', '?')} × {m.get('height', '?')} · {m.get('refresh_rate', 0) / 1000:.0f} Hz" if inch else o.get("name", ""))
        up = float(read_file("/proc/uptime", "0").split()[0])
        loka = out(["git", "-C", str(HOME / "dotfiles"), "log", "-1", "--format=%h · %cs"], 3)
        return {"host": socket.gethostname(), "vendor": vendor, "product": product,
                "cpu": f"{cpu.group(1).strip()} · {cores} threads" if cpu else "",
                # the size on the box: the kernel keeps some memory for itself
                "mem": f"{next((g for g in (4, 8, 12, 16, 24, 32, 48, 64, 96, 128) if g >= int(mem.group(1)) / 1024 / 1024), 0) or round(int(mem.group(1)) / 1048576)} GB" if mem else "", "gpu": gpus, "disk": human(disk),
                "display": disp, "os": osr.get("PRETTY_NAME", "Linux"), "kernel": os.uname().release,
                "niri": out(["niri", "--version"], 3), "loka": loka, "uptime": up}

    def show(self, r):
        if not r:
            return
        prod = r["product"]
        self.name.set_label(re.sub(r"-\w+$", "", prod) if prod else r["host"])
        self.model.set_label(" · ".join(x for x in (r["vendor"], prod.split()[-1] if prod else "") if x))
        d, h = divmod(int(r["uptime"]) // 3600, 24)
        rows = [("Chip", r["cpu"]), ("Memory", r["mem"]), *[("Graphics", g) for g in r["gpu"]], ("Storage", r["disk"]), *[("Display", x) for x in r["display"]]]
        for k, v in rows:
            if v:
                self.hw.add(info_row(k, v, copy=True))
        for k, v in (("Name", r["host"]), ("System", r["os"]), ("Kernel", r["kernel"]), ("Desktop", r["niri"]),
                     ("Dotfiles", r["loka"]), ("Up for", f"{d} days {h} hours" if d else f"{h} hours")):
            if v:
                self.sw.add(info_row(k, v, copy=True))
