"""What every pane uses: paths, helpers that run programs and write files, niri include
files, the shared widgets and the Pane base class."""
import json
import os
import re
import shlex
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
DESKTOP_JSON = CONF / "loka/desktop.json"
IDLE_ENV = CONF / "loka/idle.env"
INPUT_KDL = CONF / "niri/input.kdl"
DISPLAY_KDL = CONF / "niri/display.kdl"
DESKTOP_KDL = CONF / "niri/desktop.kdl"
NIRI_CONFIG = CONF / "niri/config.kdl"
LOKA = HOME / ".local/bin/loka"
IN_NIRI = bool(os.environ.get("NIRI_SOCKET"))

# loka's defaults (loka/shell/src/config.rs)
SHELL_DEFAULTS = {
    "clock24": True, "seconds": False, "sounds": True, "toast_secs": 5, "dnd": False, "sans": False,
    "term_opacity": 90, "night_light": False, "night_from": 20, "night_to": 7, "night_k": 3400, "loud": True,
}
# the same as the input block in niri/config.kdl
INPUT_DEFAULTS = {
    "repeat_delay": 250, "repeat_rate": 40, "layouts": ["us"],
    "tap": True, "natural": True, "dwt": True, "clickfinger": True, "tp_speed": 0.0,
    "scroll_factor": 1.0, "mouse_natural": True, "mouse_speed": 0.0, "mouse_flat": False,
    "options": [], "numlock": True, "tp_on": True, "tp_off_mouse": False, "drag": True, "drag_lock": False,
    "tp_flat": False, "tp_edge": False, "tp_left": False, "dwtp": False,
    "mouse_left": False, "mouse_middle": False, "mouse_scroll": 1.0,
}
DESKTOP_DEFAULTS = {
    "gaps": 6, "column": 0.5, "center": "on-overflow", "hot_corner": True, "back_forth": True,
    "focus_mouse": False, "warp": False, "animations": True, "slowdown": 1.0, "cursor_size": 24, "startup": [],
}
IDLE_DEFAULTS = {"LOCK_AFTER": 600, "OFF_AFTER": 601, "SLEEP_BATTERY": 0, "SLEEP_AC": 0}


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

def split_layout(code):
    m = re.fullmatch(r"([^()]+)\(([^()]+)\)", code)
    return (m.group(1), m.group(2)) if m else (code, "")


def input_kdl(s):
    pairs = [split_layout(c) for c in s["layouts"]] or [("us", "")]
    xkb = f"layout {kdl_str(','.join(a for a, _v in pairs))};"
    if any(v for _a, v in pairs):
        xkb += f" variant {kdl_str(','.join(v for _a, v in pairs))};"
    if s["options"]:
        xkb += f" options {kdl_str(','.join(s['options']))};"
    lines = ["// Written by Settings (loka-settings): change it there. Included last by config.kdl.",
             "input {", "    keyboard {",
             f"        xkb {{ {xkb} }}",
             f"        repeat-delay {int(s['repeat_delay'])}",
             f"        repeat-rate {int(s['repeat_rate'])}",
             "        numlock" if s["numlock"] else "        numlock false",
             "    }", "    touchpad {"]
    if not s["tp_on"]:
        lines.append("        off")
    if s["tp_off_mouse"]:
        lines.append("        disabled-on-external-mouse")
    if s["tp_left"]:
        lines.append("        left-handed")
    if s["dwtp"]:
        lines.append("        dwtp")
    lines.append(f"        drag {'true' if s['drag'] else 'false'}")
    if s["drag_lock"]:
        lines.append("        drag-lock")
    if s["tp_flat"]:
        lines.append('        accel-profile "flat"')
    if s["tp_edge"]:
        lines.append('        scroll-method "edge"')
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
    if s["mouse_left"]:
        lines.append("        left-handed")
    if s["mouse_middle"]:
        lines.append("        middle-emulation")
    lines.append(f"        scroll-factor {float(s['mouse_scroll']):.2f}")
    lines += ["    }", "}"]
    if len(s["layouts"]) > 1:
        # Mod+Ctrl+Space avoids clashing with Neovim/IDE Ctrl+Space completion and treesitter
        lines += ["", "binds {", '    Mod+Ctrl+Space hotkey-overlay-title="Next keyboard layout" { switch-layout "next"; }', "}"]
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
        if o.get("transform") and o["transform"] != "normal":
            lines.append(f"    transform {kdl_str(o['transform'])}")
        if o.get("pos"):
            lines.append(f"    position x={int(o['pos'][0])} y={int(o['pos'][1])}")
        vrr = o.get("vrr", "auto")
        if vrr != "off":
            lines.append("    variable-refresh-rate" + (" on-demand=true" if vrr == "auto" else ""))
        lines.append("}")
    return "\n".join(lines) + "\n"


STARTUP_GUARD = 'p=${NIRI_SOCKET%.sock}; [ "${p##*.}" = "$(systemctl --user show -p MainPID --value niri.service)" ] || exit 0; '


def desktop_kdl(d):
    base = DESKTOP_DEFAULTS
    lines = ["// Written by Settings (loka-settings): change it there. Holds only what differs from config.kdl."]
    flags = []
    if d["focus_mouse"]:
        flags.append('    focus-follows-mouse max-scroll-amount="0%"')
    if d["warp"]:
        flags.append("    warp-mouse-to-focus")
    if not d["back_forth"]:
        flags.append("    workspace-auto-back-and-forth false")
    if flags:
        lines += ["input {", *flags, "}"]
    lay = []
    if d["gaps"] != base["gaps"]:
        lay.append(f"    gaps {int(d['gaps'])}")
    if d["center"] != base["center"]:
        lay.append(f"    center-focused-column {kdl_str(d['center'])}")
    if d["column"] != base["column"]:
        lay.append(f"    default-column-width {{ proportion {float(d['column']):.5f}; }}")
    if lay:
        lines += ["layout {", *lay, "}"]
    if not d["hot_corner"]:
        lines += ["gestures {", "    hot-corners { off; }", "}"]
    if not d["animations"]:
        lines += ["animations {", "    off", "}"]
    elif d["slowdown"] != base["slowdown"]:
        lines += ["animations {", f"    slowdown {float(d['slowdown']):.2f}", "}"]
    for app in d["startup"]:
        lines.append("spawn-sh-at-startup " + kdl_str(STARTUP_GUARD + "exec gtk-launch " + shlex.quote(app)))
    return "\n".join(lines) + "\n"


def desktop_cfg():
    return read_json(DESKTOP_JSON, DESKTOP_DEFAULTS)


def desktop_set(**kw):
    d = desktop_cfg()
    d.update(kw)
    ok, err = write_niri("desktop.kdl", desktop_kdl(d))
    if ok:
        atomic_write(DESKTOP_JSON, json.dumps(d, indent=2) + "\n")
    return ok, err


def idle_read():
    v = dict(IDLE_DEFAULTS)
    for line in read_file(IDLE_ENV).splitlines():
        k, _, val = line.partition("=")
        if k in v and val.strip().isdigit():
            v[k] = int(val.strip())
    return v


def idle_set(**kw):
    v = idle_read()
    v.update(kw)
    atomic_write(IDLE_ENV, "# Written by Settings > Lock Screen and Battery; read by loka-idle\n" + "".join(f"{k}={int(x)}\n" for k, x in v.items()))
    if IN_NIRI:
        spawn(["loka-idle"])


def write_niri(include_name, text):
    ok, err = niri_validate(include_name, text)
    if not ok:
        return False, err or "niri refused the setting"
    atomic_write(CONF / "niri" / include_name, text)
    return True, ""


def write_defaults():
    """The first run: write input.kdl with today's values, so nothing changes by itself."""
    if not INPUT_KDL.exists():
        write_niri("input.kdl", input_kdl(read_json(INPUT_JSON, INPUT_DEFAULTS)))


# ---------------------------------------------------------------- widgets

CSS = """
.tile { border-radius: 2px; min-width: 26px; min-height: 26px; padding: 0;
        background: alpha(@window_fg_color, 0.08); color: @window_fg_color;
        border: 1px solid alpha(@window_fg_color, 0.16); }
.tile.red, .tile.green, .tile.blue, .tile.indigo, .tile.pink, .tile.gray, .tile.graphite {
        background: alpha(@window_fg_color, 0.08); color: @window_fg_color; }
.tile image { -gtk-icon-size: 15px; }
.sidebar-row { padding: 5px 4px; }
.sidebar-row label { font-weight: 500; }
.hero-title { font-size: 22pt; font-weight: 700; }
.hero-sub { opacity: .62; }
.joincode { font-family: monospace; font-size: 7px; line-height: 1; letter-spacing: 0;
            background: white; color: black; padding: 10px; border-radius: 0; }
.world-card { border-radius: 2px; padding: 0; }
.world-card picture { border-radius: 0; }
.world-card.selected { outline: 1px solid @accent_bg_color; outline-offset: 2px; }
.world-name { font-weight: 600; }
.keycaps { font-size: 10pt; }
.volume-value { font-feature-settings: "tnum"; }
.volume-value.over { color: @warning_color; }
levelbar.meter trough { min-height: 4px; }
levelbar.meter block { min-height: 4px; }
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
    r.handler_id = r.connect("notify::active", lambda w, _p: on_change(w.get_active()))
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


class Choice(Adw.ComboRow):
    def __init__(self, title, subtitle="", items=(), current=None, on_change=None):
        super().__init__(title=title, subtitle=subtitle or "")
        self.keys = []
        self.labels = []
        self.on_change = on_change
        self.handler_id = self.connect("notify::selected", self.changed)
        self.fill(items, current)

    def fill(self, items, current):
        keys, labels = [k for k, _l in items], [lbl for _k, lbl in items]
        self.handler_block(self.handler_id)
        if (keys, labels) != (self.keys, self.labels):
            self.keys, self.labels = keys, labels
            self.set_model(Gtk.StringList.new(labels))
        self.set_selected(keys.index(current) if current in keys else Gtk.INVALID_LIST_POSITION)
        self.handler_unblock(self.handler_id)

    def changed(self, *_):
        i = self.get_selected()
        if self.on_change and 0 <= i < len(self.keys):
            self.on_change(self.keys[i])


def button_row(title, subtitle, label, on_click):
    r = Adw.ActionRow(title=title, subtitle=subtitle or "")
    b = Gtk.Button(label=label, valign=Gtk.Align.CENTER)
    b.connect("clicked", lambda *_: on_click())
    r.add_suffix(b)
    r.button = b
    return r


def no_wheel(widget):
    found = widget.observe_controllers()
    for c in [found.get_item(i) for i in range(found.get_n_items())]:
        if isinstance(c, Gtk.EventControllerScroll):
            widget.remove_controller(c)


def scale_row(title, subtitle, lo, hi, value, on_change, marks=(), digits=0, step=1.0, left="", right="", delay=250):
    r = Adw.ActionRow(title=title, subtitle=subtitle or "")
    box = Gtk.Box(spacing=8, valign=Gtk.Align.CENTER)
    if left:
        box.append(Gtk.Label(label=left, css_classes=["dim-label", "caption"]))
    s = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, lo, hi, step)
    s.set_size_request(240, -1)
    s.set_draw_value(False)
    s.set_digits(digits)
    s.set_value(value)
    no_wheel(s)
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
        pending["id"] = GLib.timeout_add(delay, fire)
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
