"""Sound: devices, ports, volume up to 150 %, balance, every app's own volume, cards and quality."""
import array
import json
import math
import re
import subprocess
import threading
import time

from gi.repository import Adw, GLib, Gtk, Pango

from .base import (
    atomic_write, bg, button_row, Choice, CONF, link_row, no_wheel, out, Pane, run, Section,
    shell_cfg, shell_set, spawn, switch_row,
)

CLIENT = "loka-settings"
QUALITY_CONF = CONF / "pipewire/pipewire.conf.d/60-loka.conf"
RATES = (44100, 48000, 88200, 96000, 192000)
QUANTA = ((0, "Automatic"), (128, "Lowest, for playing instruments"), (256, "Low, for games and calls"), (1024, "Normal"), (2048, "Safest, never crackles"))
MONO = "node.features.audio.mono"
UNPLUG = ("device.routes.mute-on-alsa-playback-removed", "device.routes.mute-on-bluetooth-playback-removed")
HEADSET = "bluetooth.autoswitch-to-headset-profile"


def pactl(*argv):
    spawn(["pactl", *map(str, argv)])


def listing(kind):
    try:
        d = json.loads(out(["pactl", "-f", "json", "list", kind], 5) or "[]")
    except ValueError:
        return []
    return d if isinstance(d, list) else []


def levels(dev):
    return [v.get("value", 0) / 65536 * 100 for v in (dev.get("volume") or {}).values()]


def balance(values):
    if len(values) != 2 or max(values) <= 0:
        return 0.0
    left, right = values
    return (right - left) / max(values)


def spread(percent, bal, channels):
    if channels != 2:
        return [f"{percent:.0f}%"]
    return [f"{percent * min(1, 1 - bal):.1f}%", f"{percent * min(1, 1 + bal):.1f}%"]


def nice_name(dev):
    d = dev.get("description") or dev.get("name", "")
    return d.split("cAVS ", 1)[1] if "cAVS " in d else d


def plugged(dev):
    port = next((p for p in dev.get("ports") or [] if p["name"] == dev.get("active_port")), None)
    return not port or port.get("availability") != "not available"


def own(stream):
    name = (stream.get("properties") or {}).get("application.name", "")
    return name.lower().startswith("loka")


def stream_names(s):
    p = s.get("properties") or {}
    app = p.get("application.name") or p.get("node.name") or "Unknown app"
    media = p.get("media.name", "")
    return app, "" if media in ("", app, "Playback", "Record", "playback") else media


def setting_value(key):
    m = re.search(r"Value:\s*(\S+)", out(["wpctl", "settings", key], 3))
    return m.group(1) if m else ""


def setting_save(key, on):
    return run(["wpctl", "settings", "--save", key, "true" if on else "false"], 5)[0]


def quality_read():
    meta = dict(re.findall(r"key:'(clock\.[a-z-]+)' value:'([^']*)'", out(["pw-metadata", "-n", "settings"], 3)))
    try:
        text = QUALITY_CONF.read_text()
    except OSError:
        text = ""
    saved = {k: int(v) for k, v in re.findall(r"default\.clock\.(rate|quantum)\s*=\s*(\d+)", text)}
    return {"rate": int(meta.get("clock.force-rate") or 0) or saved.get("rate", 0),
            "quantum": int(meta.get("clock.force-quantum") or 0) or saved.get("quantum", 0),
            "now": int(meta.get("clock.rate") or 0)}


def quality_text(rate, quantum):
    lines = []
    if rate:
        lines += [f"    default.clock.rate = {rate}", f"    default.clock.allowed-rates = [ {rate} ]"]
    if quantum:
        lines += [f"    default.clock.quantum = {quantum}", f"    default.clock.min-quantum = {min(quantum, 32)}"]
    return "\n".join(["context.properties = {", *lines, "}"]) + "\n" if lines else ""


def quality_set(rate, quantum):
    text = quality_text(rate, quantum)
    if text:
        atomic_write(QUALITY_CONF, text)
    else:
        QUALITY_CONF.unlink(missing_ok=True)
    a = run(["pw-metadata", "-n", "settings", "0", "clock.force-rate", str(rate)], 4)[0]
    b = run(["pw-metadata", "-n", "settings", "0", "clock.force-quantum", str(quantum)], 4)[0]
    return a and b


class Meter:
    def __init__(self, bar):
        self.bar = bar
        self.proc = None
        self.source = ""

    def listen(self, source):
        if source == self.source and self.proc and self.proc.poll() is None:
            return
        self.stop()
        self.source = source
        if not source:
            return
        try:
            self.proc = subprocess.Popen(
                ["parec", "-d", source, "--raw", "--format=s16le", "--rate=8000", "--channels=1",
                 "--latency-msec=40", f"--client-name={CLIENT}", "--stream-name=level"],
                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        except OSError:
            return
        threading.Thread(target=self.read, args=(self.proc,), daemon=True).start()

    def read(self, proc):
        while chunk := proc.stdout.read(800):
            data = array.array("h", chunk[:len(chunk) // 2 * 2])
            peak = max(map(abs, data), default=0) / 32768
            shown = max(0.0, 1 + 20 * math.log10(peak) / 60) if peak > 0 else 0.0
            GLib.idle_add(self.show, proc, shown)
        proc.stdout.close()

    def show(self, proc, v):
        if proc is self.proc:
            self.bar.set_value(max(v, self.bar.get_value() - 0.06))
        return False

    def stop(self):
        if self.proc and self.proc.poll() is None:
            self.proc.terminate()
            threading.Thread(target=self.proc.wait, daemon=True).start()
        self.proc = None
        self.source = ""
        self.bar.set_value(0)


def meter_row(title):
    r = Adw.ActionRow(title=title)
    bar = Gtk.LevelBar(min_value=0, max_value=1, valign=Gtk.Align.CENTER, css_classes=["meter"])
    bar.set_size_request(240, -1)
    for name in ("low", "high", "full"):
        bar.remove_offset_value(name)
    r.add_suffix(bar)
    r.meter = Meter(bar)
    return r


class VolumeRow(Adw.PreferencesRow):
    def __init__(self, title, subtitle, icon, on_volume, on_mute):
        super().__init__(title=title, activatable=False)
        self.on_volume, self.on_mute = on_volume, on_mute
        self.quiet = False
        self.muted = False
        self.touched = 0.0
        self.pending = 0
        self.late = 0
        self.latest = (0, False)
        v = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=4, margin_start=12, margin_end=12, margin_top=8, margin_bottom=8)
        self.head = Gtk.Box(spacing=10)
        names = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, valign=Gtk.Align.CENTER, hexpand=True)
        names.append(Gtk.Label(label=title, xalign=0, ellipsize=Pango.EllipsizeMode.END))
        self.sub = Gtk.Label(label=subtitle, xalign=0, ellipsize=Pango.EllipsizeMode.END, css_classes=["dim-label", "caption"], visible=bool(subtitle))
        names.append(self.sub)
        self.head.append(names)
        v.append(self.head)
        line = Gtk.Box(spacing=8)
        self.icon = icon
        self.mute = Gtk.ToggleButton(icon_name=icon, valign=Gtk.Align.CENTER, css_classes=["flat"], tooltip_text="Mute")
        self.mute.connect("toggled", self.mute_changed)
        line.append(self.mute)
        self.scale = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 150, 1)
        self.scale.set_draw_value(False)
        self.scale.set_hexpand(True)
        no_wheel(self.scale)
        self.scale.connect("value-changed", self.volume_changed)
        line.append(self.scale)
        self.value = Gtk.Label(width_chars=6, xalign=1, css_classes=["volume-value", "dim-label"])
        line.append(self.value)
        v.append(line)
        self.set_child(v)
        self.top = 0
        self.limit(150)

    def limit(self, top):
        if top == self.top:
            return
        self.top = top
        was, self.quiet = self.quiet, True
        self.scale.clear_marks()
        self.scale.set_range(0, top)
        if top > 100:
            self.scale.add_mark(100, Gtk.PositionType.BOTTOM, None)
        self.quiet = was

    def text(self, v):
        self.value.set_label("Muted" if self.muted else f"{v:.0f} %")
        (self.value.add_css_class if v > 100.5 and not self.muted else self.value.remove_css_class)("over")
        self.mute.set_icon_name("audio-volume-muted-symbolic" if self.muted and "microphone" not in self.icon else "microphone-sensitivity-muted-symbolic" if self.muted else self.icon)

    def put(self, v, muted):
        self.latest = (v, muted)
        if time.monotonic() - self.touched < 0.6:
            if not self.late:
                self.late = GLib.timeout_add(650, self.catch_up)
            return
        self.quiet = True
        self.muted = muted
        self.mute.set_active(muted)
        self.scale.set_value(min(v, self.top))
        self.quiet = False
        self.text(v)

    def catch_up(self):
        self.late = 0
        self.put(*self.latest)
        return False

    def volume_changed(self, s):
        if self.quiet:
            return
        self.touched = time.monotonic()
        if self.muted:
            self.quiet = True
            self.mute.set_active(False)
            self.quiet = False
            self.muted = False
            self.on_mute(False)
        self.text(s.get_value())
        if not self.pending:
            self.pending = GLib.timeout_add(40, self.send)

    def send(self):
        self.pending = 0
        self.on_volume(self.scale.get_value())
        return False

    def mute_changed(self, b):
        if self.quiet:
            return
        self.touched = time.monotonic()
        self.muted = b.get_active()
        self.text(self.scale.get_value())
        self.on_mute(self.muted)


class Side:
    def __init__(self, pane, page, kind):
        self.pane, self.kind = pane, kind
        play = kind == "sink"
        self.dev = None
        self.bal = 0.0
        g = Adw.PreferencesGroup(title="Output" if play else "Input")
        self.pick = Choice("Play sound through" if play else "Use for input", on_change=lambda n: pactl(f"set-default-{kind}", n))
        g.add(self.pick)
        self.port = Choice("Port", on_change=lambda n: self.dev and pactl(f"set-{kind}-port", self.dev["name"], n))
        g.add(self.port)
        self.vol = VolumeRow("Volume", "", "audio-volume-high-symbolic" if play else "audio-input-microphone-symbolic", self.set_volume,
                             lambda on: self.dev and pactl(f"set-{kind}-mute", self.dev["name"], int(on)))
        g.add(self.vol)
        self.level = meter_row("Playing now" if play else "Microphone level")
        g.add(self.level)
        self.bal_row = Adw.ActionRow(title="Balance")
        box = Gtk.Box(spacing=8, valign=Gtk.Align.CENTER)
        box.append(Gtk.Label(label="Left", css_classes=["dim-label", "caption"]))
        self.bal_scale = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, -100, 100, 5)
        self.bal_scale.set_draw_value(False)
        self.bal_scale.set_size_request(200, -1)
        self.bal_scale.add_mark(0, Gtk.PositionType.BOTTOM, None)
        no_wheel(self.bal_scale)
        self.bal_h = self.bal_scale.connect("value-changed", self.set_balance)
        box.append(self.bal_scale)
        box.append(Gtk.Label(label="Right", css_classes=["dim-label", "caption"]))
        self.bal_row.add_suffix(box)
        self.bal_at = 0.0
        g.add(self.bal_row)
        if play:
            test = Adw.ActionRow(title="Test the speakers", subtitle="A voice says which side is playing")
            for name, chan, wav in (("Left", "front-left", "Front_Left"), ("Right", "front-right", "Front_Right")):
                b = Gtk.Button(label=name, valign=Gtk.Align.CENTER)
                b.connect("clicked", lambda _b, c=chan, w=wav: self.test(c, w))
                test.add_suffix(b)
            g.add(test)
        page.add(g)
        self.group = g

    def test(self, channel, wav):
        if self.dev:
            spawn(["paplay", f"--client-name={CLIENT}", "-d", self.dev["name"], "--channels=1", f"--channel-map={channel}", f"/usr/share/sounds/alsa/{wav}.wav"])

    def set_volume(self, v):
        if self.dev:
            pactl(f"set-{self.kind}-volume", self.dev["name"], *spread(v, self.bal, len(levels(self.dev))))

    def set_balance(self, s):
        self.bal = s.get_value() / 100
        self.bal_at = time.monotonic()
        self.set_volume(self.vol.scale.get_value())

    def show(self, devs, default, top):
        self.dev = next((d for d in devs if d["name"] == default), None)
        self.pick.fill([(d["name"], nice_name(d)) for d in devs if plugged(d) or d is self.dev], default)
        has = self.dev is not None
        self.group.set_description("" if devs else "The sound system is not running.")
        for r in (self.vol, self.level, self.bal_row, self.port):
            r.set_visible(has)
        if not has:
            self.level.meter.stop()
            return
        ports = self.dev.get("ports") or []
        self.port.fill([(p["name"], p["description"] + (" (unplugged)" if p.get("availability") == "not available" else "")) for p in ports], self.dev.get("active_port"))
        self.port.set_visible(len(ports) > 1)
        lv = levels(self.dev)
        self.vol.limit(max(top, 100))
        self.vol.put(max(lv, default=0), bool(self.dev.get("mute")))
        self.bal_row.set_visible(len(lv) == 2)
        if time.monotonic() - self.bal_at > 0.6:
            self.bal = balance(lv)
            self.bal_scale.handler_block(self.bal_h)
            self.bal_scale.set_value(round(self.bal * 100))
            self.bal_scale.handler_unblock(self.bal_h)
        if self.pane.live:
            self.level.meter.listen(self.dev.get("monitor_source", "") if self.kind == "sink" else self.dev["name"])


class Streams:
    def __init__(self, page, title, kind, device):
        self.sec = Section(page, title)
        self.kind, self.device = kind, device
        self.rows = {}
        self.sec.set([])

    def show(self, streams, devs):
        want = {s["index"]: s for s in streams if not own(s) and s.get("volume")}
        if set(want) != set(self.rows):
            self.rows = {i: self.rows.get(i) or self.make(i, s) for i, s in want.items()}
            self.sec.set(self.rows.values())
        targets = [(d["index"], nice_name(d)) for d in devs if plugged(d)]
        for i, s in want.items():
            r = self.rows[i]
            app, media = stream_names(s)
            r.sub.set_label(media)
            r.sub.set_visible(bool(media))
            r.channels = len(levels(s))
            r.bal = balance(levels(s))
            r.put(max(levels(s), default=0), bool(s.get("mute")))
            r.route.set(targets, s.get(self.device))

    def make(self, i, s):
        app, media = stream_names(s)
        icon = "audio-volume-high-symbolic" if self.kind == "sink-input" else "audio-input-microphone-symbolic"
        r = VolumeRow(app, media, icon, lambda v: pactl(f"set-{self.kind}-volume", i, *spread(v, r.bal, r.channels)), lambda on: pactl(f"set-{self.kind}-mute", i, int(on)))
        r.channels, r.bal = 2, 0.0
        r.route = Route(lambda dev: pactl(f"move-{self.kind}", i, dev))
        r.head.append(r.route.widget)
        return r


class Route:
    def __init__(self, on_change):
        self.items = []
        self.widget = Gtk.DropDown(valign=Gtk.Align.CENTER, tooltip_text="Device for this app")
        self.widget.add_css_class("flat")
        self.h = self.widget.connect("notify::selected", self.changed)
        self.on_change = on_change

    def set(self, items, current):
        self.widget.handler_block(self.h)
        if items != self.items:
            self.items = items
            self.widget.set_model(Gtk.StringList.new([lbl for _k, lbl in items]))
        keys = [k for k, _l in items]
        self.widget.set_selected(keys.index(current) if current in keys else Gtk.INVALID_LIST_POSITION)
        self.widget.handler_unblock(self.h)
        self.widget.set_visible(len(items) > 1)

    def changed(self, *_):
        i = self.widget.get_selected()
        if 0 <= i < len(self.items):
            self.on_change(self.items[i][0])


class Cards:
    def __init__(self, page):
        self.sec = Section(page, "Devices", "Every sound card, with its mode and the volume of each output and input.")
        self.sig = None
        self.vols = {}
        self.sec.set([])

    def show(self, cards, sinks, sources):
        def devs(card):
            return [(k, d) for k, ds in (("sink", sinks), ("source", sources)) for d in ds
                    if (d.get("properties") or {}).get("device.name") == card["name"] and plugged(d)]
        sig = json.dumps([[c["name"], c.get("active_profile"), [(k, p.get("available")) for k, p in (c.get("profiles") or {}).items()],
                           [(k, p.get("latency_offset"), p.get("availability")) for k, p in (c.get("ports") or {}).items()],
                           [d["name"] for _k, d in devs(c)]] for c in cards])
        if sig != self.sig:
            self.sig = sig
            opened = {r.card for r in self.sec.rows if r.get_expanded()}
            self.vols = {}
            self.sec.set([self.make(c, devs(c), c["name"] in opened) for c in cards])
        for ds in (sinks, sources):
            for d in ds:
                r = self.vols.get(d["name"])
                if r:
                    r.channels, r.bal = len(levels(d)), balance(levels(d))
                    r.put(max(levels(d), default=0), bool(d.get("mute")))

    def make(self, c, devs, opened):
        props = c.get("properties") or {}
        profiles = c.get("profiles") or {}
        active = c.get("active_profile")
        x = Adw.ExpanderRow(title=GLib.markup_escape_text(props.get("device.description") or c["name"]),
                            subtitle=GLib.markup_escape_text((profiles.get(active) or {}).get("description", "")))
        x.card = c["name"]
        usable = [(k, p["description"]) for k, p in sorted(profiles.items(), key=lambda kp: -kp[1].get("priority", 0)) if p.get("available", True) or k == active]
        x.add_row(Choice("Mode", "", usable, active, lambda n: pactl("set-card-profile", c["name"], n)))
        for kind, d in devs:
            r = VolumeRow(nice_name(d), "Output" if kind == "sink" else "Input", "audio-volume-high-symbolic" if kind == "sink" else "audio-input-microphone-symbolic",
                          lambda v, k=kind, n=d["name"]: pactl(f"set-{k}-volume", n, *spread(v, self.vols[n].bal, self.vols[n].channels)),
                          lambda on, k=kind, n=d["name"]: pactl(f"set-{k}-mute", n, int(on)))
            r.channels, r.bal = 2, 0.0
            self.vols[d["name"]] = r
            x.add_row(r)
        for name, p in (c.get("ports") or {}).items():
            if active not in (p.get("profiles") or []) or p.get("availability") == "not available":
                continue
            ms = int(re.match(r"-?\d+", str(p.get("latency_offset", 0)) or "0").group() or 0) / 1000
            s = Adw.SpinRow.new_with_range(-2000, 2000, 10)
            s.set_title(f"Sound delay: {p['description']}")
            s.set_subtitle("Milliseconds. Raise or lower it when lips and voice do not match.")
            s.set_value(ms)
            s.timer = 0

            def later(w, port=name):
                if w.timer:
                    GLib.source_remove(w.timer)

                def fire():
                    w.timer = 0
                    pactl("set-port-latency-offset", c["name"], port, int(w.get_value() * 1000))
                    return False
                w.timer = GLib.timeout_add(500, fire)
            s.connect("notify::value", lambda w, _p, f=later: f(w))
            x.add_row(s)
        x.set_expanded(opened)
        return x


class Sound(Pane):
    id, title, icon, color, group = "sound", "Sound", "audio-volume-high-symbolic", "pink", 1
    keywords = "volume louder boost speaker output input microphone headphones alert effects mute balance port profile card apps mixer level meter latency delay sample rate quality mono bluetooth hdmi"

    def build(self):
        self.live = False
        self.sub = None
        self.timer = 0
        self.busy = False
        self.again = False
        c = shell_cfg()
        p = Adw.PreferencesPage()
        self.output = Side(self, p, "sink")
        self.loud = switch_row("Louder than 100 %", "Volume goes to 150 % here, on the volume keys and in the bar. Small speakers can distort up there.",
                               c["loud"], self.set_loud)
        self.output.group.add(self.loud)
        self.playing = Streams(p, "Apps playing sound", "sink-input", "sink")
        self.input = Side(self, p, "source")
        self.recording = Streams(p, "Apps using the microphone", "source-output", "source")
        self.cards = Cards(p)
        q = Adw.PreferencesGroup(title="Listening")
        self.mono = switch_row("Play stereo as mono", "Both sides play the same sound, for one earbud or one ear", False, lambda on: self.save(MONO, on))
        self.unplug = switch_row("Mute when headphones unplug", "The speakers stay quiet when a cable or Bluetooth drops", False, lambda on: self.save_all(UNPLUG, on))
        self.headset = switch_row("Bluetooth headset microphone", "Switch the headset to call mode when an app records. Music sounds worse during that time.", True, lambda on: self.save(HEADSET, on))
        for r in (self.mono, self.unplug, self.headset):
            q.add(r)
        p.add(q)
        e = Adw.PreferencesGroup(title="Sound effects")
        self.effects = switch_row("Play sound effects", "Clicks, toggles, notifications and alerts from the desktop", c["sounds"], lambda on: shell_set(sounds=on))
        e.add(self.effects)
        p.add(e)
        a = Adw.PreferencesGroup(title="Quality")
        self.rate = Choice("Sample rate", "Automatic suits almost everything", on_change=lambda _k: self.set_quality())
        self.quantum = Choice("Delay", "Shorter reacts faster and uses more power", on_change=lambda _k: self.set_quality())
        a.add(self.rate)
        a.add(self.quantum)
        a.add(button_row("Restart the sound system", "When sound is stuck. Everything that plays stops for a second.", "Restart", self.restart))
        a.add(link_row("Bluetooth headphones…", "Connect them here first", lambda: self.win.show_pane("bluetooth"), "go-next-symbolic"))
        p.add(a)
        p.connect("map", lambda *_: self.start())
        p.connect("unmap", lambda *_: self.stop())
        return p

    def shown(self):
        if self.widget and self.widget.get_mapped():
            self.refresh()
            self.refresh_settings()

    def start(self):
        if self.live:
            return
        self.live = True
        self.watch()
        self.refresh()
        self.refresh_settings()

    def stop(self):
        self.live = False
        if self.sub and self.sub.poll() is None:
            self.sub.terminate()
        self.sub = None
        self.output.level.meter.stop()
        self.input.level.meter.stop()

    def watch(self):
        try:
            self.sub = subprocess.Popen(["pactl", "subscribe"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        except OSError:
            return

        def read(proc):
            for line in proc.stdout:
                if " on client " not in line:
                    GLib.idle_add(self.poke)
            proc.stdout.close()
            proc.wait()
            GLib.timeout_add_seconds(2, self.lost, proc)
        threading.Thread(target=read, args=(self.sub,), daemon=True).start()

    def lost(self, proc):
        if self.live and proc is self.sub:
            self.watch()
            self.refresh()
        return False

    def poke(self):
        if self.live and not self.timer:
            self.timer = GLib.timeout_add(90, self.poked)
        return False

    def poked(self):
        self.timer = 0
        self.refresh()
        return False

    @staticmethod
    def read():
        return {"sinks": listing("sinks"),
                "sources": [s for s in listing("sources") if not s["name"].endswith(".monitor")],
                "playing": listing("sink-inputs"), "recording": listing("source-outputs"), "cards": listing("cards"),
                "sink": out(["pactl", "get-default-sink"], 3), "source": out(["pactl", "get-default-source"], 3)}

    def refresh(self):
        if self.busy:
            self.again = True
            return
        self.busy = True
        bg(self.read, self.show)

    def show(self, r):
        self.busy = False
        if r:
            top = 150 if shell_cfg()["loud"] else 100
            self.output.show(r["sinks"], r["sink"], top)
            self.input.show(r["sources"], r["source"], top)
            self.playing.show(r["playing"], r["sinks"])
            self.recording.show(r["recording"], r["sources"])
            self.cards.show(r["cards"], r["sinks"], r["sources"])
        if self.again:
            self.again = False
            self.refresh()

    def refresh_settings(self):
        bg(lambda: ({k: setting_value(k) for k in (MONO, *UNPLUG, HEADSET)}, quality_read()), self.show_settings)

    def show_settings(self, r):
        if not r:
            return
        s, q = r
        for row, on, known in ((self.mono, s[MONO] == "true", s[MONO]), (self.unplug, all(s[k] == "true" for k in UNPLUG), s[UNPLUG[0]]), (self.headset, s[HEADSET] == "true", s[HEADSET])):
            row.handler_block(row.handler_id)
            row.set_active(on)
            row.handler_unblock(row.handler_id)
            row.set_visible(bool(known))
        now = f" ({q['now'] / 1000:g} kHz)" if q["now"] and not q["rate"] else ""
        self.rate.fill([(0, "Automatic" + now)] + [(x, f"{x / 1000:g} kHz") for x in RATES], q["rate"])
        quanta = list(QUANTA) + ([(q["quantum"], f"{q['quantum']} samples")] if q["quantum"] not in dict(QUANTA) else [])
        self.quantum.fill(quanta, q["quantum"])

    def save(self, key, on):
        self.save_all((key,), on)

    def save_all(self, keys, on):
        bg(lambda: all([setting_save(k, on) for k in keys]), lambda ok: ok or self.toast("The sound system did not take that setting"))

    def set_loud(self, on):
        shell_set(loud=on)
        if not on and self.output.dev and max(levels(self.output.dev), default=0) > 100:
            self.output.set_volume(100)
        self.refresh()

    def set_quality(self):
        rate, quantum = self.rate.keys[self.rate.get_selected()], self.quantum.keys[self.quantum.get_selected()]
        bg(lambda: quality_set(rate, quantum), lambda ok: ok or self.toast("The sound system did not take that setting"))

    def restart(self):
        bg(lambda: run(["systemctl", "--user", "restart", "wireplumber", "pipewire", "pipewire-pulse"], 20),
           lambda r: self.toast("Sound restarted" if r and r[0] else "Sound did not restart"))
