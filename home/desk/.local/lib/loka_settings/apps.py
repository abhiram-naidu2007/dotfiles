"""Default Apps and Startup Apps."""
from gi.repository import Adw, Gio, GLib, Gtk

from .base import Choice, desktop_cfg, info_row, Section
from .windows import NiriPane

KINDS = [
    ("Web browser", ("x-scheme-handler/http", "x-scheme-handler/https", "text/html", "application/xhtml+xml", "x-scheme-handler/about", "x-scheme-handler/unknown")),
    ("Mail", ("x-scheme-handler/mailto",)),
    ("Files", ("inode/directory",)),
    ("Text and code", ("text/plain", "text/markdown", "application/json", "text/x-python", "text/x-csrc", "text/x-c++src", "text/x-rust", "application/x-shellscript", "application/toml", "application/x-yaml", "text/css", "text/x-log")),
    ("PDF", ("application/pdf",)),
    ("Pictures", ("image/png", "image/jpeg", "image/gif", "image/webp", "image/bmp", "image/tiff", "image/avif", "image/heic")),
    ("Vector pictures", ("image/svg+xml",)),
    ("Video", ("video/mp4", "video/x-matroska", "video/webm", "video/quicktime", "video/x-msvideo", "video/mpeg")),
    ("Music", ("audio/mpeg", "audio/flac", "audio/ogg", "audio/x-wav", "audio/mp4", "audio/x-vorbis+ogg", "audio/x-opus+ogg")),
    ("Archives", ("application/zip", "application/x-tar", "application/x-compressed-tar", "application/x-7z-compressed", "application/vnd.rar")),
    ("Documents", ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", "application/msword", "application/vnd.oasis.opendocument.text")),
    ("Spreadsheets", ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "application/vnd.ms-excel", "application/vnd.oasis.opendocument.spreadsheet", "text/csv")),
    ("Presentations", ("application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/vnd.ms-powerpoint", "application/vnd.oasis.opendocument.presentation")),
]


class DefaultApps(NiriPane):
    id, title, icon, color, group = "defaults", "Default Apps", "preferences-desktop-apps-symbolic", "indigo", 3
    keywords = "open with browser mail email files text editor pdf pictures images video music archive documents file type mime association"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup(description="The app that opens each kind of file or link.")
        self.rows = []
        for name, types in KINDS:
            r = Choice(name, "", on_change=lambda app, ts=types, n=name: self.pick(app, ts, n))
            g.add(r)
            self.rows.append((r, types))
        p.add(g)
        return p

    def shown(self):
        if not self.widget:
            return
        for r, types in self.rows:
            now = Gio.AppInfo.get_default_for_type(types[0], False)
            apps = {a.get_id(): a.get_display_name() for a in Gio.AppInfo.get_all_for_type(types[0]) if a.get_id()}
            if now and now.get_id():
                apps[now.get_id()] = now.get_display_name()
            items = sorted(apps.items(), key=lambda kv: kv[1].lower())
            r.fill(items, now.get_id() if now else None)
            r.set_sensitive(bool(items))
            r.set_subtitle("" if items else "No app for this is installed")

    def pick(self, app_id, types, name):
        app = Gio.DesktopAppInfo.new(app_id)
        if not app:
            self.toast("That app is gone")
            return
        try:
            for t in types:
                if t == types[0] or any(a.get_id() == app_id for a in Gio.AppInfo.get_all_for_type(t)):
                    app.set_as_default_for_type(t)
        except GLib.Error as e:
            self.toast(f"{name}: {e.message}")


class StartupApps(NiriPane):
    id, title, icon, color, group = "startup", "Startup Apps", "system-run-symbolic", "indigo", 3
    keywords = "autostart login session launch start automatically"

    def build(self):
        p = Adw.PreferencesPage()
        self.sec = Section(p, "Open at login", "These start each time you log in.")
        add = Gtk.Button(icon_name="list-add-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Add an app")
        add.connect("clicked", lambda *_: self.add())
        self.sec.g.set_header_suffix(add)
        b = Adw.PreferencesGroup(title="Part of the desktop", description="These always start; the desktop needs them.")
        for name, what in (("loka", "Bar, island, notifications"), ("loka-idle", "Screen lock and sleep"), ("niri-fill", "A lone window fills the screen"), ("Thunar", "Files, waiting in the background"), ("KDE Connect", "Your phone, when installed")):
            b.add(info_row(name, what))
        p.add(b)
        self.show_apps()
        return p

    def show_apps(self):
        rows = []
        for app_id in desktop_cfg()["startup"]:
            app = Gio.DesktopAppInfo.new(app_id + ".desktop")
            r = Adw.ActionRow(title=GLib.markup_escape_text(app.get_display_name() if app else app_id), subtitle="" if app else "Not installed any more")
            if app and app.get_icon():
                r.add_prefix(Gtk.Image(gicon=app.get_icon(), pixel_size=32))
            x = Gtk.Button(icon_name="user-trash-symbolic", valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Remove")
            x.connect("clicked", lambda _b, a=app_id: self.change(remove=a))
            r.add_suffix(x)
            rows.append(r)
        self.sec.set(rows or [Adw.ActionRow(title="No apps yet", subtitle="Add one with the + button")])

    def change(self, remove=None, add=None):
        now = [a for a in desktop_cfg()["startup"] if a not in (remove, add)]
        if self.put(startup=now + ([add] if add else [])):
            self.show_apps()

    def add(self):
        items = sorted(((a.get_id()[:-8], a.get_display_name()) for a in Gio.AppInfo.get_all() if a.should_show() and (a.get_id() or "").endswith(".desktop")), key=lambda kv: kv[1].lower())
        dlg = Adw.AlertDialog(heading="Open an app at login")
        combo = Choice("App", "", items, items[0][0] if items else None)
        combo.set_expression(Gtk.PropertyExpression.new(Gtk.StringObject, None, "string"))
        combo.set_enable_search(True)
        lb = Gtk.ListBox(css_classes=["boxed-list"])
        lb.append(combo)
        dlg.set_extra_child(lb)
        dlg.add_response("cancel", "Cancel")
        dlg.add_response("add", "Add")
        dlg.set_response_appearance("add", Adw.ResponseAppearance.SUGGESTED)
        dlg.connect("response", lambda _d, r: r == "add" and combo.get_selected() < len(items) and self.change(add=items[combo.get_selected()][0]))
        dlg.present(self.win)
