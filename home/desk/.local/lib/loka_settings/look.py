"""Appearance, Notifications and the Lock Screen."""
import hashlib
import json
import os
from pathlib import Path

from gi.repository import Adw, Gdk, GLib, Gtk

from .base import (
    atomic_write, bg, HOME, IDLE_ENV, IN_NIRI, info_row, link_row, LOKA, out, Pane, read_file,
    run, shell_cfg, shell_set, spawn, STATE, switch_row, tile, toggle_group,
)


# -- Appearance --------------------------------------------------------------

# the worlds as ~/dotfiles/src/theme/worlds.json lists them (one file for every program)
try:
    WORLDS = [(k, w["title"]) for k, w in json.loads((Path.home() / "dotfiles/src/theme/worlds.json").read_text()).items()]
except (OSError, ValueError, KeyError):
    WORLDS = [("signal", "Signal"), ("velvet", "Velvet"), ("prism", "Prism"), ("noir", "Noir")]


def video_frame(path):
    """A still from a video wallpaper, cached by the file's name and age."""
    try:
        st = os.stat(path)
    except OSError:
        return ""
    cache = Path(os.environ.get("XDG_CACHE_HOME", HOME / ".cache")) / "loka-settings"
    f = cache / (hashlib.sha1(f"{path}\0{int(st.st_mtime)}".encode()).hexdigest()[:16] + ".png")
    if not f.exists():
        cache.mkdir(parents=True, exist_ok=True)
        run(["nice", "ffmpeg", "-v", "error", "-ss", "2", "-i", path, "-frames:v", "1", "-vf", "scale=360:-2", "-y", str(f)], 30)
    return str(f) if f.exists() else ""


class Appearance(Pane):
    id, title, icon, color, group = "appearance", "Appearance", "applications-graphics-symbolic", "graphite", 1
    keywords = "world theme colour color wallpaper dark light paper mood live terminal opacity"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup(title="World", description="Each world brings its own colours to every app, and its wallpapers.")
        self.flow = Gtk.FlowBox(selection_mode=Gtk.SelectionMode.NONE, max_children_per_line=4, min_children_per_line=2,
                                column_spacing=14, row_spacing=14, homogeneous=True)
        self.cards = {}
        for wid, name in WORLDS:
            b = Gtk.Button(css_classes=["flat", "world-card"])
            v = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
            pic = Gtk.Picture(content_fit=Gtk.ContentFit.COVER, can_shrink=True)
            pic.set_size_request(150, 90)
            v.append(pic)
            v.append(Gtk.Label(label=name, css_classes=["world-name"]))
            b.set_child(v)
            b.connect("clicked", lambda _b, w=wid: self.set_world(w))
            self.cards[wid] = (b, pic)
            self.flow.append(b)
        g.add(self.flow)
        p.add(g)
        m = Adw.PreferencesGroup(title="Look")
        mode = read_file(STATE / "rice/mode", "night")
        mr = Adw.ActionRow(title="Mood", subtitle="Night uses the world's colours; Paper is cream and ink for reading")
        mr.add_suffix(toggle_group([("night", "Night"), ("paper", "Paper")], mode, lambda n: spawn(["rice", "mode", n])))
        m.add(mr)
        m.add(link_row("Choose a wallpaper…", "Pictures, videos and math scenes of the world", [str(LOKA), "msg", "worlds"], "go-next-symbolic"))
        p.add(m)
        t = Adw.PreferencesGroup(title="Terminal")
        tr = Adw.ActionRow(title="Background", subtitle="How much of the wallpaper shows through")
        tr.add_suffix(toggle_group([("80", "Clear"), ("90", "Tinted"), ("100", "Solid")], str(shell_cfg()["term_opacity"]), lambda n: shell_set(term_opacity=int(n))))
        t.add(tr)
        p.add(t)
        f = Adw.PreferencesGroup(title="Text", description="Sized like a Mac's: 13 pt reads the same here as on a MacBook.")
        f.add(info_row("Interface", "Inter 10.5"))
        f.add(info_row("Terminal", "11 pt"))
        p.add(f)
        self.load_thumbs()
        self.mark()
        return p

    def mark(self):
        cur = read_file(STATE / "rice/world")
        for wid, (b, _p) in self.cards.items():
            (b.add_css_class if wid == cur else b.remove_css_class)("selected")

    def set_world(self, w):
        spawn(["rice", "world", w])
        # mark it at once; the world itself takes a second or two to arrive
        for wid, (b, _p) in self.cards.items():
            (b.add_css_class if wid == w else b.remove_css_class)("selected")

    def load_thumbs(self):
        def read():
            from gi.repository import GdkPixbuf
            r = {}
            for wid, _n in WORLDS:
                last = read_file(STATE / f"rice/world-{wid}")
                pick = ""
                for line in out(["nice", "rice", "world-walls", wid], 60).splitlines():
                    path, kind, _th = (line.split("|") + ["", ""])[:3]
                    if not pick or path == last:
                        pick = path if kind == "picture" else video_frame(path)
                    if path == last:
                        break
                try:
                    r[wid] = GdkPixbuf.Pixbuf.new_from_file_at_scale(pick, 360, -1, True) if pick else None
                except GLib.Error:
                    r[wid] = None
            return r

        def show(r):
            for wid, pb in (r or {}).items():
                if pb:
                    self.cards[wid][1].set_paintable(Gdk.Texture.new_for_pixbuf(pb))
        bg(read, show)


# -- Notifications ------------------------------------------------------------

class Notifications(Pane):
    id, title, icon, color, group = "notifications", "Notifications", "preferences-system-notifications-symbolic", "red", 1
    keywords = "do not disturb focus banner toast alerts sound quiet"

    def build(self):
        c = shell_cfg()
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        dnd = switch_row("Do Not Disturb", "Notifications wait quietly in the list", c["dnd"], lambda on: shell_set(dnd=on))
        dnd.add_prefix(tile("weather-clear-night-symbolic", "indigo", 32))
        g.add(dnd)
        p.add(g)
        b = Adw.PreferencesGroup(title="Banners")
        tr = Adw.ActionRow(title="Show banners for")
        tr.add_suffix(toggle_group([("3", "3 s"), ("5", "5 s"), ("8", "8 s")], str(c["toast_secs"]), lambda n: shell_set(toast_secs=int(n))))
        b.add(tr)
        b.add(switch_row("Play a sound", "With each banner, and for alerts", c["sounds"], lambda on: shell_set(sounds=on)))
        p.add(b)
        h = Adw.PreferencesGroup()
        h.add(link_row("Open Notification Centre", "Earlier notifications, grouped by app", [str(LOKA), "msg", "notifications"], "go-next-symbolic"))
        p.add(h)
        return p


# -- Lock Screen ----------------------------------------------------------------

IDLE_CHOICES = [(60, "1 minute"), (120, "2 minutes"), (300, "5 minutes"), (600, "10 minutes"), (1200, "20 minutes"), (1800, "30 minutes"), (3600, "1 hour"), (0, "Never")]


def idle_read():
    v = {"LOCK_AFTER": 600, "OFF_AFTER": 601}
    for line in read_file(IDLE_ENV).splitlines():
        k, _, val = line.partition("=")
        if k in v and val.strip().isdigit():
            v[k] = int(val.strip())
    return v


class Lock(Pane):
    id, title, icon, color, group = "lock", "Lock Screen", "system-lock-screen-symbolic", "graphite", 2
    keywords = "idle sleep screen saver password lock display off timeout"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        v = idle_read()
        labels = [lbl for _s, lbl in IDLE_CHOICES]
        secs = [s for s, _l in IDLE_CHOICES]

        def nearest(x):
            if x == 0:
                return secs.index(0)
            return min(range(len(secs) - 1), key=lambda i: abs(secs[i] - x))
        self.lock = Adw.ComboRow(title="Lock the screen when inactive for", model=Gtk.StringList.new(labels))
        self.lock.add_prefix(tile(self.icon, self.color, 32))
        self.lock.set_selected(nearest(v["LOCK_AFTER"]))
        self.off = Adw.ComboRow(title="Turn the display off when inactive for", model=Gtk.StringList.new(labels))
        self.off.add_prefix(tile("video-display-symbolic", "blue", 32))
        self.off.set_selected(nearest(v["OFF_AFTER"] - 1 if v["OFF_AFTER"] % 60 == 1 else v["OFF_AFTER"]))
        for r in (self.lock, self.off):
            r.connect("notify::selected", lambda *_: self.save())
            g.add(r)
        p.add(g)
        n = Adw.PreferencesGroup()
        n.add(info_row("Before sleep", "Always locks"))
        n.add(link_row("Lock now", "", [str(HOME / ".local/bin/desk"), "lock"], "system-lock-screen-symbolic"))
        p.add(n)
        self.secs = secs
        return p

    def save(self):
        lock = self.secs[self.lock.get_selected()]
        off = self.secs[self.off.get_selected()]
        # the screen goes dark a second after it locks when both times are the same
        if off and lock and off == lock:
            off += 1
        atomic_write(IDLE_ENV, f"# Written by Settings > Lock Screen; read by loka-idle\nLOCK_AFTER={lock}\nOFF_AFTER={off}\n")
        if IN_NIRI:
            spawn(["loka-idle"])
