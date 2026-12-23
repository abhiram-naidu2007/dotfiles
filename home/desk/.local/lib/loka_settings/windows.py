"""Windows and Accessibility."""
import re

from gi.repository import Adw

from .base import (
    atomic_write, bg, Choice, CONF, desktop_cfg, desktop_set, HOME, link_row, out, Pane, run, scale_row,
    switch_row,
)
from .sound import MONO, setting_save, setting_value

IFACE = "org.gnome.desktop.interface"
CURSOR_FILES = ((HOME / ".cache/theme/niri.kdl", r"(xcursor-size )\d+"),
                (CONF / "gtk-3.0/settings.ini", r"(gtk-cursor-theme-size=)\d+"),
                (CONF / "gtk-4.0/settings.ini", r"(gtk-cursor-theme-size=)\d+"))


class NiriPane(Pane):
    def put(self, **kw):
        ok, err = desktop_set(**kw)
        if not ok:
            self.toast(f"niri refused it: {err}")
        return ok


class Windows(NiriPane):
    id, title, icon, color, group = "windows", "Windows", "focus-windows-symbolic", "blue", 1
    keywords = "window manager tiling gaps focus follows mouse pointer hot corner overview column width center workspace niri"

    def build(self):
        d = desktop_cfg()
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup(title="Layout")
        g.add(scale_row("Space between windows", "", 0, 32, d["gaps"], lambda v: self.put(gaps=int(v)), left="None", right="Wide"))
        widths = [(1 / 3, "A third"), (0.5, "Half"), (2 / 3, "Two thirds"), (1.0, "Full")]
        g.add(Choice("Width of a new window", "A lone window still fills the screen", widths, min((w for w, _ in widths), key=lambda w: abs(w - d["column"])), lambda w: self.put(column=w)))
        g.add(Choice("Keep the focused window in the middle", "", [("never", "Never"), ("on-overflow", "When it does not fit"), ("always", "Always")], d["center"], lambda c: self.put(center=c)))
        p.add(g)
        f = Adw.PreferencesGroup(title="Focus")
        f.add(switch_row("Focus follows the pointer", "Point at a window to type in it", d["focus_mouse"], lambda on: self.put(focus_mouse=on)))
        f.add(switch_row("Pointer follows the focus", "The pointer jumps to a window you reach with the keyboard", d["warp"], lambda on: self.put(warp=on)))
        p.add(f)
        w = Adw.PreferencesGroup(title="Workspaces")
        w.add(switch_row("Overview from the top-left corner", "Push the pointer into the corner", d["hot_corner"], lambda on: self.put(hot_corner=on)))
        w.add(switch_row("Same key goes back", "Super+2 on workspace 2 returns to the last one", d["back_forth"], lambda on: self.put(back_forth=on)))
        p.add(w)
        a = Adw.PreferencesGroup(title="Animations")
        a.add(switch_row("Animate windows", "", d["animations"], lambda on: self.put(animations=on)))
        a.add(Choice("Speed", "", [(0.5, "Fast"), (1.0, "Normal"), (1.5, "Slow"), (2.5, "Very slow")], d["slowdown"], lambda s: self.put(slowdown=s)))
        p.add(a)
        return p


def cursor_set(size):
    for path, pattern in CURSOR_FILES:
        try:
            text = path.read_text()
        except OSError:
            continue
        new = re.sub(pattern, lambda m: m.group(1) + str(size), text)
        if new != text:
            atomic_write(path, new)
    return run(["gsettings", "set", IFACE, "cursor-size", str(size)], 4)[0]


class Accessibility(NiriPane):
    id, title, icon, color, group = "accessibility", "Accessibility", "preferences-desktop-accessibility-symbolic", "blue", 2
    keywords = "text size larger bigger cursor pointer size reduce motion animations mono audio hearing vision"

    def build(self):
        p = Adw.PreferencesPage()
        v = Adw.PreferencesGroup(title="Seeing")
        self.text = Choice("Text size", "In apps that follow the desktop", on_change=lambda s: run(["gsettings", "set", IFACE, "text-scaling-factor", str(s)], 4))
        v.add(self.text)
        self.cursor = Choice("Pointer size", "Open apps may keep the old size until they restart", on_change=self.set_cursor)
        v.add(self.cursor)
        v.add(link_row("Make everything larger…", "Size, in Displays", lambda: self.win.show_pane("displays"), "go-next-symbolic"))
        p.add(v)
        m = Adw.PreferencesGroup(title="Motion")
        self.motion = switch_row("Reduce motion", "Windows and apps change without animations", False, self.set_motion)
        m.add(self.motion)
        p.add(m)
        h = Adw.PreferencesGroup(title="Hearing")
        self.mono = switch_row("Play stereo as mono", "Both sides play the same sound", False, self.set_mono)
        h.add(self.mono)
        p.add(h)
        t = Adw.PreferencesGroup(title="Typing and pointing")
        t.add(link_row("Key repeat and compose key…", "", lambda: self.win.show_pane("keyboard"), "go-next-symbolic"))
        t.add(link_row("Left-handed clicks and speed…", "", lambda: self.win.show_pane("trackpad"), "go-next-symbolic"))
        p.add(t)
        return p

    def shown(self):
        if self.widget:
            bg(lambda: (out(["gsettings", "get", IFACE, "text-scaling-factor"], 3), setting_value(MONO)), self.fill)

    @staticmethod
    def quiet(row, on):
        row.handler_block(row.handler_id)
        row.set_active(on)
        row.handler_unblock(row.handler_id)

    def fill(self, r):
        scale, mono = r or ("", "")
        try:
            now = round(float(scale), 2)
        except ValueError:
            now = 1.0
        sizes = [(0.9, "Smaller"), (1.0, "Normal"), (1.1, "Large"), (1.25, "Larger"), (1.5, "Largest")]
        self.text.fill(sizes if now in dict(sizes) else [*sizes, (now, f"{now * 100:.0f} %")], now)
        d = desktop_cfg()
        self.cursor.fill([(24, "Normal"), (32, "Large"), (48, "Larger"), (64, "Largest")], d["cursor_size"])
        self.quiet(self.motion, not d["animations"])
        self.quiet(self.mono, mono == "true")
        self.mono.set_visible(bool(mono))

    def set_cursor(self, size):
        if self.put(cursor_size=size):
            bg(lambda: cursor_set(size))

    def set_motion(self, on):
        if self.put(animations=not on):
            bg(lambda: run(["gsettings", "set", IFACE, "enable-animations", "false" if on else "true"], 4))

    def set_mono(self, on):
        bg(lambda: setting_save(MONO, on), lambda ok: ok or self.toast("The sound system did not take that setting"))
