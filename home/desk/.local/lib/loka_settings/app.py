"""The window: the sidebar of panes, search, and the application that opens it."""
import sys

from gi.repository import Adw, Gdk, Gio, GLib, Gtk, NM, Pango

from .base import (
    APP_ID, CSS, tile, write_defaults,
)
from .apps import DefaultApps, StartupApps
from .devices import Battery, Displays, Keyboard, Trackpad
from .look import Appearance, Lock, Notifications
from .net import Bluetooth, Network, Wifi
from .people import Account, Printers, Updates
from .sound import Sound
from .system import About, DateTime, Shortcuts, Storage
from .windows import Accessibility, Windows
import loka_settings


PANES = [Wifi, Network, Bluetooth, Sound, Displays, Appearance, Windows, Notifications, Battery,
         Lock, Keyboard, Trackpad, Shortcuts, Accessibility, DefaultApps, StartupApps, Printers,
         DateTime, Account, Updates, Storage, About]


# ---------------------------------------------------------------- window

class Window(Adw.ApplicationWindow):
    def __init__(self, app):
        super().__init__(application=app, title="Settings", default_width=1000, default_height=700)
        self.set_size_request(360, 400)
        self.nm = NM.Client.new(None)
        self.panes = [cls(self) for cls in PANES]
        self.by_id = {p.id: p for p in self.panes}

        # sidebar
        self.search = Gtk.SearchEntry(placeholder_text="Search", margin_start=10, margin_end=10, margin_bottom=6)
        self.list = Gtk.ListBox(css_classes=["navigation-sidebar"])
        self.list.set_header_func(self.header)
        self.list.set_filter_func(self.filter)
        for p in self.panes:
            row = Gtk.ListBoxRow()
            row.pane = p
            b = Gtk.Box(spacing=10, css_classes=["sidebar-row"])
            b.append(tile(p.icon, p.color))
            b.append(Gtk.Label(label=p.title, xalign=0, ellipsize=Pango.EllipsizeMode.END))
            row.set_child(b)
            self.list.append(row)
        self.list.connect("row-selected", self.on_row)
        self.search.connect("search-changed", self.on_search)
        self.search.connect("activate", self.on_search_go)
        sv = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        sv.append(self.search)
        sv.append(Gtk.ScrolledWindow(child=self.list, vexpand=True, hscrollbar_policy=Gtk.PolicyType.NEVER))
        st = Adw.ToolbarView(content=sv)
        st.add_top_bar(Adw.HeaderBar(show_title=False))
        side = Adw.NavigationPage(title="Settings", child=st)

        # content
        self.stack = Gtk.Stack(transition_type=Gtk.StackTransitionType.CROSSFADE, transition_duration=120)
        self.toasts = Adw.ToastOverlay(child=self.stack)
        self.ct = Adw.ToolbarView(content=self.toasts)
        self.ct.add_top_bar(Adw.HeaderBar())
        self.content = Adw.NavigationPage(title="", child=self.ct)

        self.split = Adw.NavigationSplitView(sidebar=side, content=self.content, min_sidebar_width=220, max_sidebar_width=260)
        self.set_content(self.split)
        bp = Adw.Breakpoint.new(Adw.BreakpointCondition.parse("max-width: 640sp"))
        bp.add_setter(self.split, "collapsed", True)
        self.add_breakpoint(bp)

        keys = Gtk.EventControllerKey()
        keys.connect("key-pressed", self.on_key)
        self.add_controller(keys)

    def header(self, row, before):
        if before and before.pane.group != row.pane.group and not self.search.get_text():
            row.set_header(Gtk.Separator(margin_top=6, margin_bottom=6, margin_start=8, margin_end=8))
        else:
            row.set_header(None)

    def filter(self, row):
        q = self.search.get_text().lower().strip()
        if not q:
            return True
        hay = f"{row.pane.title} {row.pane.keywords}".lower()
        return all(any(w2.startswith(w) for w2 in hay.split()) or w in hay for w in q.split())

    def on_search(self, _e):
        self.list.invalidate_filter()
        self.list.invalidate_headers()

    def on_search_go(self, _e):
        for p in self.panes:
            row = self.row_of(p.id)
            if row and row.get_child_visible() and self.filter(row):
                self.list.select_row(row)
                return

    def row_of(self, pid):
        i = 0
        while (row := self.list.get_row_at_index(i)) is not None:
            if row.pane.id == pid:
                return row
            i += 1
        return None

    def on_row(self, _l, row):
        if not row:
            return
        p = row.pane
        w = p.get()
        if not self.stack.get_child_by_name(p.id):
            self.stack.add_named(w, p.id)
        self.stack.set_visible_child_name(p.id)
        self.content.set_title(p.title)
        self.split.set_show_content(True)
        p.shown()

    def show_pane(self, pid):
        row = self.row_of(pid if pid in self.by_id else "wifi")
        if row:
            self.list.select_row(row)

    def on_key(self, _c, keyval, _code, state):
        ctrl = state & Gdk.ModifierType.CONTROL_MASK
        if ctrl and keyval in (Gdk.KEY_f, Gdk.KEY_F):
            self.search.grab_focus()
            return True
        if ctrl and keyval in (Gdk.KEY_w, Gdk.KEY_q) or keyval == Gdk.KEY_Escape and not self.search.get_text():
            self.close()
            return True
        return False

    def toast(self, text):
        self.toasts.add_toast(Adw.Toast(title=GLib.markup_escape_text(text), timeout=4))


ALIASES = {"wi-fi": "wifi", "wireless": "wifi", "ethernet": "network", "hotspot": "network", "vpn": "network", "bt": "bluetooth",
           "audio": "sound", "display": "displays", "theme": "appearance", "world": "appearance", "notification": "notifications",
           "power": "battery", "idle": "lock", "keys": "shortcuts", "mouse": "trackpad", "touchpad": "trackpad", "time": "datetime",
           "clock": "datetime", "disk": "storage", "volume": "sound", "mixer": "sound", "brightness": "displays",
           "apps": "defaults", "autostart": "startup", "printer": "printers", "user": "account", "password": "account",
           "update": "updates", "a11y": "accessibility", "language": "datetime", "region": "datetime"}


class App(Adw.Application):
    def __init__(self):
        super().__init__(application_id=APP_ID, flags=Gio.ApplicationFlags.HANDLES_COMMAND_LINE)
        self.win = None

    def do_startup(self):
        Adw.Application.do_startup(self)
        css = Gtk.CssProvider()
        css.load_from_string(CSS)
        Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)

    def do_command_line(self, cl):
        args = cl.get_arguments()[1:]
        if not self.win:
            self.win = Window(self)
        pane = (args[0].lower() if args else "") or ""
        self.win.show_pane(ALIASES.get(pane, pane) or "wifi")
        self.win.present()
        return 0


def main():
    if sys.argv[1:2] == ["--defaults"]:
        write_defaults()
        return 0
    if sys.argv[1:2] in (["-h"], ["--help"]):
        print(loka_settings.__doc__)
        return 0
    write_defaults()
    return App().run(sys.argv)
