"""Printers, your account and software updates."""
import os
import pwd
import shutil
import time
from pathlib import Path

from gi.repository import Adw, Gdk, Gio, GLib, Gtk

from .base import bg, button_row, Choice, info_row, link_row, out, Pane, run, Section, spawn


class Printers(Pane):
    id, title, icon, color, group = "printers", "Printers", "printer-symbolic", "gray", 3
    keywords = "print printer cups queue jobs paper scanner"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        self.default = Choice("Default printer", on_change=lambda n: bg(lambda: run(["lpoptions", "-d", n], 5)))
        self.default.set_visible(False)
        g.add(self.default)
        self.none = Adw.ActionRow(title="No printers yet", subtitle="Network printers often appear by themselves")
        self.none.set_visible(False)
        g.add(self.none)
        p.add(g)
        self.list = Section(p, "Printers")
        self.jobs = Section(p, "Waiting to print")
        self.list.set([])
        self.jobs.set([])
        m = Adw.PreferencesGroup()
        if shutil.which("system-config-printer"):
            m.add(link_row("Add or change printers…", "", ["system-config-printer"]))
        m.add(link_row("Printer server page", "localhost:631, for everything CUPS can do", ["xdg-open", "http://localhost:631"]))
        p.add(m)
        return p

    def shown(self):
        if self.widget:
            bg(self.read, self.show)

    @staticmethod
    def read():
        names = out(["lpstat", "-e"], 6).split()
        default = out(["lpstat", "-d"], 6).rpartition(": ")[2].strip()
        states = {}
        for ln in out(["lpstat", "-p"], 6).splitlines():
            w = ln.split()
            if len(w) > 2 and w[0] == "printer":
                states[w[1]] = ln.split(" ", 2)[2].split(".")[0]
        jobs = [ln.split()[0] for ln in out(["lpstat", "-o"], 6).splitlines() if ln.split()]
        return names, default, states, jobs

    def show(self, r):
        names, default, states, jobs = r or ([], "", {}, [])
        self.default.fill([(n, n.replace("_", " ")) for n in names], default)
        self.default.set_visible(bool(names))
        self.none.set_visible(not names)
        self.list.set([info_row(n.replace("_", " "), states.get(n, "Ready")) for n in names])
        rows = []
        for j in jobs:
            rows.append(button_row(j, "", "Cancel", lambda j=j: bg(lambda: run(["cancel", j], 8), lambda _r: self.shown())))
        self.jobs.set(rows)


class Account(Pane):
    id, title, icon, color, group = "account", "Account", "avatar-default-symbolic", "gray", 4
    keywords = "user name password picture avatar login photo"

    def build(self):
        me = pwd.getpwuid(os.getuid())
        self.path = f"/org/freedesktop/Accounts/User{os.getuid()}"
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        top = Adw.ActionRow(title=GLib.markup_escape_text(me.pw_name), subtitle=GLib.markup_escape_text(me.pw_dir))
        self.face = Adw.Avatar(size=56, text=me.pw_gecos.split(",")[0] or me.pw_name, show_initials=True, margin_top=8, margin_bottom=8)
        top.add_prefix(self.face)
        b = Gtk.Button(label="Choose a picture…", valign=Gtk.Align.CENTER)
        b.connect("clicked", lambda *_: self.choose())
        top.add_suffix(b)
        g.add(top)
        self.name = Adw.EntryRow(title="Full name", show_apply_button=True, text=me.pw_gecos.split(",")[0])
        self.name.connect("apply", lambda e: self.call("SetRealName", e.get_text().strip(), "Name changed"))
        g.add(self.name)
        g.add(button_row("Password", "Opens a terminal that asks for the old one first", "Change…", lambda: spawn(["ghostty", "-e", "sh", "-c", "passwd; printf '\\nPress Enter to close.'; read -r _"])))
        p.add(g)
        i = Adw.PreferencesGroup(title="Details")
        i.add(info_row("Shell", me.pw_shell))
        i.add(info_row("Administrator", "Yes" if "sudo" in out(["id", "-nG"], 3).split() else "No"))
        p.add(i)
        self.load_face()
        return p

    def call(self, method, value, done):
        def go():
            bus = Gio.bus_get_sync(Gio.BusType.SYSTEM, None)
            bus.call_sync("org.freedesktop.Accounts", self.path, "org.freedesktop.Accounts.User", method,
                          GLib.Variant("(s)", (value,)), None, Gio.DBusCallFlags.ALLOW_INTERACTIVE_AUTHORIZATION, 120000, None)
            return True
        bg(go, lambda ok: (self.toast(done if ok else "That did not change"), self.load_face()))

    def load_face(self):
        def read():
            bus = Gio.bus_get_sync(Gio.BusType.SYSTEM, None)
            v = bus.call_sync("org.freedesktop.Accounts", self.path, "org.freedesktop.DBus.Properties", "Get",
                              GLib.Variant("(ss)", ("org.freedesktop.Accounts.User", "IconFile")), None, Gio.DBusCallFlags.NONE, 4000, None)
            return v.unpack()[0]

        def show(path):
            if path and Path(path).is_file():
                try:
                    self.face.set_custom_image(Gdk.Texture.new_from_filename(path))
                except GLib.Error:
                    self.face.set_custom_image(None)
        bg(read, show)

    def choose(self):
        f = Gtk.FileFilter(name="Pictures")
        f.add_mime_type("image/png")
        f.add_mime_type("image/jpeg")
        dlg = Gtk.FileDialog(title="Choose a picture", default_filter=f)

        def done(d, res):
            try:
                path = d.open_finish(res).get_path()
            except GLib.Error:
                return
            if path:
                self.call("SetIconFile", path, "Picture changed")
        dlg.open(self.win, None, done)


class Updates(Pane):
    id, title, icon, color, group = "updates", "Software Update", "software-update-available-symbolic", "gray", 4
    keywords = "upgrade packages apt security install sources"

    def build(self):
        p = Adw.PreferencesPage()
        g = Adw.PreferencesGroup()
        self.head = button_row("Looking…", "", "Update…", lambda: spawn(["update-manager"]))
        self.head.button.set_visible(bool(shutil.which("update-manager")))
        g.add(self.head)
        p.add(g)
        self.list = Section(p, "Ready to install")
        self.list.set([])
        m = Adw.PreferencesGroup()
        if shutil.which("software-properties-gtk"):
            m.add(link_row("Update sources and schedule…", "", ["software-properties-gtk"]))
            p.add(m)
        return p

    def shown(self):
        if self.widget:
            bg(self.read, self.show)

    @staticmethod
    def read():
        pkgs = []
        for ln in out(["env", "LC_ALL=C", "apt", "list", "--upgradable"], 40).splitlines():
            name, _, rest = ln.partition("/")
            f = rest.split()
            if len(f) >= 3:
                pkgs.append((name, f[1], "-security" in f[0]))
        stamps = [x.stat().st_mtime for x in (Path("/var/lib/apt/periodic/update-success-stamp"), Path("/var/lib/apt/lists/partial")) if x.exists()]
        return pkgs, max(stamps, default=0), Path("/run/reboot-required").exists()

    def show(self, r):
        if not r:
            self.head.set_title("Could not read the package list")
            return
        pkgs, when, reboot = r
        sec = sum(1 for p in pkgs if p[2])
        self.head.set_title(f"{len(pkgs)} updates" if len(pkgs) != 1 else "1 update")
        if not pkgs:
            self.head.set_title("Up to date")
        bits = [f"{sec} for security" if sec else "", time.strftime("Checked %-d %B, %H:%M", time.localtime(when)) if when else "", "Restart to finish the last update" if reboot else ""]
        self.head.set_subtitle(" · ".join(b for b in bits if b))
        rows = [info_row(n, v) for n, v, _s in sorted(pkgs, key=lambda x: (not x[2], x[0]))[:60]]
        if len(pkgs) > 60:
            rows.append(Adw.ActionRow(title=f"and {len(pkgs) - 60} more"))
        self.list.set(rows)
