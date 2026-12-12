"""What every pane uses: paths, helpers that run programs and write files, niri include
files, the shared widgets and the Pane base class."""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

from gi.repository import Adw, GLib, Gtk, Pango

APP_ID = "dev.loka.Settings"
HOME = Path.home()
CONF = Path(os.environ.get("XDG_CONFIG_HOME", HOME / ".config"))
STATE = Path(os.environ.get("XDG_STATE_HOME", HOME / ".local/state"))
SHELL_JSON = CONF / "loka/shell.json"
INPUT_JSON = CONF / "loka/input.json"
DISPLAY_JSON = CONF / "loka/display.json"
IDLE_ENV = CONF / "loka/idle.env"
INPUT_KDL = CONF / "niri/input.kdl"
DISPLAY_KDL = CONF / "niri/display.kdl"
NIRI_CONFIG = CONF / "niri/config.kdl"
LOKA = HOME / ".local/bin/loka"
IN_NIRI = bool(os.environ.get("NIRI_SOCKET"))

# loka's defaults (loka/shell/src/config.rs)
SHELL_DEFAULTS = {
    "clock24": True, "seconds": False, "sounds": True, "toast_secs": 5, "dnd": False,
    "term_opacity": 90, "night_light": False, "night_from": 20, "night_to": 7, "night_k": 3400,
}
# the same as the input block in niri/config.kdl
INPUT_DEFAULTS = {
    "repeat_delay": 220, "repeat_rate": 50, "layouts": ["us"],
    "tap": True, "natural": True, "dwt": True, "clickfinger": True, "tp_speed": 0.0,
    "scroll_factor": 1.0, "mouse_natural": True, "mouse_speed": 0.0, "mouse_flat": False,
}


# ---------------------------------------------------------------- helpers

def run(argv, timeout=8, stdin=None):
    """(ok, stdout) of a command; never raises."""
    try:
        p = subprocess.run(argv, capture_output=True, text=True, timeout=timeout, input=stdin)
        return p.returncode == 0, p.stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return False, ""


def out(argv, timeout=8):
    return run(argv, timeout)[1]


def spawn(argv):
    """Start a program on its own: it outlives this window."""
    try:
        subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL, start_new_session=True)
        return True
    except OSError:
        return False


def bg(fn, done=None):
    """Run fn off the main thread; done(result) runs on it afterwards."""
    def work():
        try:
            r = fn()
        except Exception as e:  # a failed read shows as missing data, never a crash
            print("loka-settings:", e, file=sys.stderr)
            r = None
        if done:
            GLib.idle_add(lambda: (done(r), False)[1])
    threading.Thread(target=work, daemon=True).start()


def atomic_write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=path.parent, prefix=f".{path.name}.")
    with os.fdopen(fd, "w") as f:
        f.write(text)
    os.replace(tmp, path)


def read_json(path, defaults):
    try:
        d = json.loads(path.read_text())
        return {**defaults, **{k: v for k, v in d.items() if k in defaults}} | {k: v for k, v in d.items() if k not in defaults}
    except (OSError, ValueError):
        return dict(defaults)


def read_file(path, default=""):
    try:
        return Path(path).read_text().strip()
    except OSError:
        return default


def shell_cfg():
    return read_json(SHELL_JSON, SHELL_DEFAULTS)


def shell_set(**kw):
    """Change loka's settings: read fresh (loka writes the file too), change, tell loka."""
    c = read_json(SHELL_JSON, SHELL_DEFAULTS)
    c.update(kw)
    atomic_write(SHELL_JSON, json.dumps(c, indent=2) + "\n")
    spawn([str(LOKA), "msg", "config"])


def human(n):
    for unit in ("B", "KB", "MB", "GB", "TB"):
        if n < 1000 or unit == "TB":
            return f"{n:.0f} {unit}" if unit in ("B", "KB") else f"{n:.1f} {unit}"
        n /= 1000
    return f"{n:.1f} TB"


def kdl_str(s):
    return '"' + str(s).replace("\\", "\\\\").replace('"', '\\"') + '"'


def niri_validate(include_name, text):
    """Is the main niri config still valid with `text` as the include file? (ok, error)"""
    if not shutil.which("niri") or not NIRI_CONFIG.exists():
        return True, ""
    main = NIRI_CONFIG.resolve().read_text()
    with tempfile.TemporaryDirectory() as d:
        inc = Path(d) / include_name
        inc.write_text(text)
        main = main.replace(f'"~/.config/niri/{include_name}"', kdl_str(inc))
        m = Path(d) / "config.kdl"
        m.write_text(main)
        try:
            p = subprocess.run(["niri", "validate", "-c", str(m)], capture_output=True, text=True, timeout=10)
        except (OSError, subprocess.SubprocessError) as e:
            return False, str(e)
        err = [ln.strip(" ×│╰─") for ln in re.sub(r"\x1b\[[0-9;]*m", "", p.stderr).splitlines()]
        reasons = [ln for ln in err if ln and not ln.startswith(("Error", "╭", "·")) and not ln[:1].isdigit()]
        return p.returncode == 0, (reasons[-1] if reasons else "") if p.returncode else ""


# ---------------------------------------------------------------- niri files

def input_kdl(s):
    lines = ["// Written by Settings (loka-settings): change it there. Included last by config.kdl.",
             "input {", "    keyboard {",
             f"        xkb {{ layout {kdl_str(','.join(s['layouts']) or 'us')}; }}",
             f"        repeat-delay {int(s['repeat_delay'])}",
             f"        repeat-rate {int(s['repeat_rate'])}",
             "    }", "    touchpad {"]
    if s["tap"]:
        lines.append("        tap")
    if s["dwt"]:
        lines.append("        dwt")
    lines.append(f"        click-method {kdl_str('clickfinger' if s['clickfinger'] else 'button-areas')}")
    if s["natural"]:
        lines.append("        natural-scroll")
    lines += [f"        accel-speed {float(s['tp_speed']):.2f}",
              f"        scroll-factor {float(s['scroll_factor']):.2f}",
              "    }", "    mouse {"]
    if s["mouse_natural"]:
        lines.append("        natural-scroll")
    lines.append(f"        accel-speed {float(s['mouse_speed']):.2f}")
    if s["mouse_flat"]:
        lines.append('        accel-profile "flat"')
    lines += ["    }", "}"]
    if len(s["layouts"]) > 1:
        # the Mac's input-source shortcut
        lines += ["", "binds {", '    Ctrl+Space hotkey-overlay-title="Next keyboard layout" { switch-layout "next"; }', "}"]
    return "\n".join(lines) + "\n"


def display_kdl(d):
    lines = ["// Written by Settings (loka-settings): change it there. Included before config.kdl's outputs."]
    for name, o in sorted(d.items()):
        lines.append(f"output {kdl_str(name)} {{")
        if o.get("off"):
            lines.append("    off")
        if o.get("mode"):
            lines.append(f"    mode {kdl_str(o['mode'])}")
        if o.get("scale"):
            lines.append(f"    scale {float(o['scale']):g}")
        lines.append("    variable-refresh-rate on-demand=true")
        lines.append("}")
    return "\n".join(lines) + "\n"


def write_niri(include_name, text):
    ok, err = niri_validate(include_name, text)
    if not ok:
        return False, err or "niri refused the setting"
    atomic_write(CONF / "niri" / include_name, text)
    return True, ""


def write_defaults():
    """The first run: write the files with today's values, so nothing changes by itself."""
    if not INPUT_KDL.exists():
        write_niri("input.kdl", input_kdl(read_json(INPUT_JSON, INPUT_DEFAULTS)))


# ---------------------------------------------------------------- widgets

CSS = """
.tile { border-radius: 7px; min-width: 26px; min-height: 26px; color: white; padding: 0; }
.tile image { -gtk-icon-size: 15px; }
.tile.blue { background: #0a84ff; }
.tile.green { background: #30d158; }
.tile.red { background: #ff453a; }
.tile.pink { background: #ff375f; }
.tile.orange { background: #ff9f0a; }
.tile.purple { background: #bf5af2; }
.tile.indigo { background: #5e5ce6; }
.tile.teal { background: #40c8e0; }
.tile.gray { background: #8e8e93; }
.tile.graphite { background: #48484a; }
.sidebar-row { padding: 5px 4px; }
.sidebar-row label { font-weight: 500; }
.hero-title { font-size: 22pt; font-weight: 700; }
.hero-sub { opacity: .62; }
.joincode { font-family: monospace; font-size: 7px; line-height: 1; letter-spacing: 0;
            background: white; color: black; padding: 10px; border-radius: 8px; }
.world-card { border-radius: 12px; padding: 0; }
.world-card picture { border-radius: 10px; }
.world-card.selected { outline: 3px solid @accent_bg_color; outline-offset: 2px; }
.world-name { font-weight: 600; }
.keycaps { font-size: 10pt; }
.big-number { font-size: 26pt; font-weight: 700; font-feature-settings: "tnum"; }
"""


def tile(icon, color, size=26):
    b = Gtk.Box(halign=Gtk.Align.CENTER, valign=Gtk.Align.CENTER)
    b.add_css_class("tile")
    b.add_css_class(color)
    b.set_size_request(size, size)
    b.set_hexpand(False)
    img = Gtk.Image(icon_name=icon, halign=Gtk.Align.CENTER, valign=Gtk.Align.CENTER, hexpand=True)
    # fill the square, but never ask the row for more width
    b.set_hexpand_set(True)
    b.append(img)
    return b


def switch_row(title, subtitle, active, on_change):
    r = Adw.SwitchRow(title=title, subtitle=subtitle or "")
    r.set_active(bool(active))
    r.connect("notify::active", lambda w, _p: on_change(w.get_active()))
    return r


def info_row(title, value="", icon=None, copy=False):
    r = Adw.ActionRow(title=title)
    lbl = Gtk.Label(label=value, selectable=copy, ellipsize=Pango.EllipsizeMode.END, xalign=1)
    lbl.add_css_class("dim-label")
    r.add_suffix(lbl)
    r.value = lbl
    if icon:
        r.add_prefix(Gtk.Image.new_from_icon_name(icon))
    return r


def link_row(title, subtitle, argv_or_fn, icon="adw-external-link-symbolic"):
    r = Adw.ActionRow(title=title, subtitle=subtitle or "", activatable=True)
    r.add_suffix(Gtk.Image.new_from_icon_name(icon))
    r.connect("activated", lambda *_: argv_or_fn() if callable(argv_or_fn) else spawn(argv_or_fn))
    return r


def toggle_group(options, active, on_change):
    """A segmented control: options = [(name, label)]."""
    g = Adw.ToggleGroup(valign=Gtk.Align.CENTER)
    for name, label in options:
        g.add(Adw.Toggle(name=str(name), label=label))
    g.set_active_name(str(active))
    g.connect("notify::active-name", lambda w, _p: on_change(w.get_active_name()))
    return g


def scale_row(title, subtitle, lo, hi, value, on_change, marks=(), digits=0, step=1.0, left="", right=""):
    r = Adw.ActionRow(title=title, subtitle=subtitle or "")
    box = Gtk.Box(spacing=8, valign=Gtk.Align.CENTER)
    if left:
        box.append(Gtk.Label(label=left, css_classes=["dim-label", "caption"]))
    s = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, lo, hi, step)
    s.set_size_request(240, -1)
    s.set_draw_value(False)
    s.set_digits(digits)
    s.set_value(value)
    for m in marks:
        s.add_mark(m, Gtk.PositionType.BOTTOM, None)
    box.append(s)
    if right:
        box.append(Gtk.Label(label=right, css_classes=["dim-label", "caption"]))
    r.add_suffix(box)
    pending = {"id": 0, "quiet": False}

    def changed(w):
        if pending["quiet"]:
            return
        # apply when the slider rests: a drag sends dozens of values
        if pending["id"]:
            GLib.source_remove(pending["id"])

        def fire():
            pending["id"] = 0
            on_change(w.get_value())
            return False
        pending["id"] = GLib.timeout_add(250, fire)
    s.connect("value-changed", changed)

    def quiet(v):
        """Show a value read from the system without sending it back."""
        pending["quiet"] = True
        s.set_value(v)
        pending["quiet"] = False
    r.scale = s
    r.quiet = quiet
    return r


class Section:
    """A group whose rows are rebuilt from data."""

    def __init__(self, page, title, description=""):
        self.g = Adw.PreferencesGroup(title=title, description=description)
        page.add(self.g)
        self.rows = []

    def set(self, rows):
        for r in self.rows:
            self.g.remove(r)
        self.rows = list(rows)
        for r in self.rows:
            self.g.add(r)
        self.g.set_visible(bool(self.rows))


# ---------------------------------------------------------------- panes

class Pane:
    id = ""
    title = ""
    icon = ""
    color = "gray"
    keywords = ""
    group = 0

    def __init__(self, win):
        self.win = win
        self.widget = None

    def toast(self, text):
        self.win.toast(text)

    def build(self):
        raise NotImplementedError

    def shown(self):
        pass

    def get(self):
        if self.widget is None:
            self.widget = self.build()
        return self.widget
