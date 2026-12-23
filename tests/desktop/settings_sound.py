#!/usr/bin/python3 -I
import array, json, os, shutil, subprocess, sys, tempfile, time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LIB = os.path.join(REPO, "home", "desk", ".local", "lib")
WP = """wireplumber.profiles = {
  main = {
    hardware.audio = disabled
    hardware.bluetooth = disabled
    hardware.video-capture = disabled
    monitor.alsa = disabled
    monitor.alsa-midi = disabled
    monitor.bluez = disabled
    monitor.bluez-midi = disabled
    monitor.libcamera = disabled
    monitor.v4l2 = disabled
  }
}
"""


def pactl(kind):
    return json.loads(subprocess.run(["pactl", "-f", "json", "list", kind], capture_output=True, text=True, timeout=8).stdout or "[]")


def percent(d):
    return [round(v["value"] / 655.36) for v in d["volume"].values()]


def sink(name):
    return next(s for s in pactl("sinks") if s["name"] == name)


def child():
    sys.path.insert(0, LIB)
    import loka_settings.app as m
    from gi.repository import GLib
    ctx = GLib.MainContext.default()
    app = m.App()
    app.register(None)
    app.win = m.Window(app)
    app.win.show_pane("sound")
    app.win.present()
    s = app.win.by_id["sound"]

    def spin(sec):
        end = time.monotonic() + sec
        while time.monotonic() < end:
            ctx.iteration(False)
            time.sleep(0.004)

    def until(fn, what, limit=8):
        end = time.monotonic() + limit
        while time.monotonic() < end:
            spin(0.08)
            try:
                if fn():
                    print("ok   ", what, flush=True)
                    return
            except (StopIteration, KeyError, IndexError, AttributeError):
                pass
        raise AssertionError(what)

    def shot(name):
        if os.environ.get("SHOTS"):
            spin(0.5)
            subprocess.run(["ffmpeg", "-v", "error", "-f", "x11grab", "-video_size", "1280x1400", "-i", os.environ["DISPLAY"], "-frames:v", "1", "-y", f"{os.environ['SHOTS']}/{name}.png"])

    out = s.output
    until(lambda: out.dev and out.dev["name"] == "one", "the default output is shown")
    until(lambda: len(s.playing.rows) == 1, "an app that plays gets its own row")
    until(lambda: len(s.recording.rows) == 1, "an app that records gets its own row, the level meters do not")
    out.vol.scale.set_value(140)
    until(lambda: percent(sink("one")) == [140, 140], "volume goes to 140 %")
    out.bal_scale.set_value(-50)
    until(lambda: percent(sink("one")) == [140, 70], "balance turns the right side down")
    spin(0.9)
    out.vol.scale.set_value(80)
    until(lambda: percent(sink("one")) == [80, 40], "volume keeps the balance")
    out.vol.mute.set_active(True)
    until(lambda: sink("one")["mute"], "mute")
    spin(0.9)
    out.vol.scale.set_value(60)
    until(lambda: not sink("one")["mute"], "moving the volume unmutes")
    row = next(iter(s.playing.rows.values()))
    row.scale.set_value(120)
    until(lambda: percent(next(x for x in pactl("sink-inputs") if x["properties"].get("application.name") == "tester"))[0] == 120, "one app's volume goes to 120 %")
    row.route.widget.set_selected([k for k, _l in row.route.items].index(sink("two")["index"]))
    until(lambda: next(x for x in pactl("sink-inputs") if x["properties"].get("application.name") == "tester")["sink"] == sink("two")["index"], "one app moves to another output")
    subprocess.run(["pactl", "set-sink-volume", "one", "33%"], check=True)
    until(lambda: round(out.vol.scale.get_value()) == 33, "a change made elsewhere shows up by itself")
    subprocess.run(["pactl", "set-default-sink", "two"], check=True)
    until(lambda: out.dev["name"] == "two", "a new default output shows up by itself")
    until(lambda: out.level.meter.bar.get_value() > 0.3, "the level meter moves with the sound")
    subprocess.run(["pactl", "set-sink-volume", "two", "150%"], check=True)
    until(lambda: round(out.vol.scale.get_value()) == 150, "150 % is shown as 150 %")
    shot("sound")
    osd = [os.path.join(REPO, "home", "desk", ".local", "lib", "desk", "osd.sh"), "vol"]

    def key(way, gap=0.35):
        time.sleep(gap)
        subprocess.run([*osd, way], check=True)
        return percent(sink("two"))

    subprocess.run(["pactl", "set-default-sink", "one"], check=True)
    until(lambda: out.dev["name"] == "one", "back to the first output")
    subprocess.run(["pactl", "set-sink-volume", "one", "100%"], check=True)
    for side, args in ((0, ("front-left", "Front_Left")), (1, ("front-right", "Front_Right"))):
        rec = subprocess.Popen(["parec", "--client-name=recorder", "-d", "one.monitor", "--raw", "--format=s16le", "--channels=2", "--rate=48000", "--latency-msec=50"], stdout=subprocess.PIPE)
        out.test(*args)
        spin(1.5)
        rec.terminate()
        heard = array.array("h", rec.communicate()[0][: 48000 * 4])
        peaks = [max(map(abs, heard[c::2]), default=0) for c in (0, 1)]
        assert peaks[side] > 1000 and peaks[1 - side] < 50, f"speaker test {args[0]}: {peaks}"
    print("ok    the speaker test plays on one side only", flush=True)
    subprocess.run(["pactl", "set-default-sink", "two"], check=True)
    until(lambda: out.dev["name"] == "two", "and to the second")
    subprocess.run(["pactl", "set-sink-volume", "two", "95%", "47.5%"], check=True)
    assert key("up") == [100, 50], "the volume key loses the balance"
    held = [key("up", 0)[0] for _ in range(6)]
    assert held == [100] * 6, f"a held key must stop at 100 %: {held}"
    assert key("up") == [105, 52] or percent(sink("two")) == [105, 53], percent(sink("two"))
    subprocess.run(["pactl", "set-sink-volume", "two", "149%"], check=True)
    assert key("up")[0] == 150 and key("up")[0] == 150, "the key stops at 150 %"
    assert key("down")[0] == 145, percent(sink("two"))
    print("ok    volume keys: keep the balance, pause at 100 %, stop at 150 %", flush=True)
    subprocess.run(["pactl", "set-sink-volume", "two", "150%"], check=True)
    until(lambda: round(out.vol.scale.get_value()) == 150, "back at 150 %")
    s.loud.set_active(False)
    until(lambda: max(percent(sink("two"))) == 100, "without the louder switch the volume comes down to 100 %")
    assert key("up")[0] == 100, "the key goes past 100 % with the louder switch off"
    from loka_settings import sound
    assert sound.quality_set(96000, 256), "pw-metadata refused"
    q = sound.quality_read()
    assert (q["rate"], q["quantum"]) == (96000, 256) and "rate = 96000" in sound.QUALITY_CONF.read_text(), q
    assert sound.quality_set(0, 0) and not sound.QUALITY_CONF.exists()
    print("ok    sample rate and delay are set, saved and cleared", flush=True)
    app.win.show_pane("displays")
    until(lambda: not s.live and s.sub is None and out.level.meter.proc is None, "nothing listens once the pane is left")
    if os.environ.get("SHOTS"):
        for p in m.PANES:
            app.win.show_pane(p.id)
            spin(1.0)
            shot(p.id)


def main():
    for tool in ("Xvfb", "pipewire", "wireplumber", "pipewire-pulse", "pactl", "parec", "pacat", "dbus-run-session"):
        if not shutil.which(tool):
            print(f"skip  settings sound: {tool} not installed")
            return 0
    if not os.environ.get("SOUND_TEST_DIR"):
        tmp = tempfile.mkdtemp(prefix="settings-sound-")
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "NIRI_SOCKET", "DBUS_SESSION_BUS_ADDRESS", "PULSE_SERVER", "PIPEWIRE_REMOTE")}
        for d in ("config/wireplumber/wireplumber.conf.d", "state", "cache"):
            os.makedirs(os.path.join(tmp, d))
        with open(os.path.join(tmp, "config/wireplumber/wireplumber.conf.d/test.conf"), "w") as f:
            f.write(WP)
        env.update(SOUND_TEST_DIR=tmp, XDG_RUNTIME_DIR=tmp, XDG_CONFIG_HOME=tmp + "/config", XDG_STATE_HOME=tmp + "/state",
                   XDG_CACHE_HOME=tmp + "/cache", GDK_BACKEND="x11", GTK_A11Y="none", NO_AT_BRIDGE="1", GSETTINGS_BACKEND="memory", PYTHONDONTWRITEBYTECODE="1")
        try:
            return subprocess.run(["dbus-run-session", "--", "/usr/bin/python3", "-I", os.path.abspath(__file__)], env=env, timeout=170).returncode
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    procs = []
    quiet = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
    try:
        r, w = os.pipe()
        procs.append(subprocess.Popen(["Xvfb", "-displayfd", str(w), "-screen", "0", "1280x1400x24", "-nolisten", "tcp"], pass_fds=(w,), **quiet))
        os.close(w)
        with os.fdopen(r) as f:
            os.environ["DISPLAY"] = ":" + f.readline().strip()
        for name in ("pipewire", "wireplumber", "pipewire-pulse"):
            procs.append(subprocess.Popen([name], **quiet))
            time.sleep(0.7)
        if pactl("cards"):
            print("FAIL  the private sound server sees real sound cards; stopping before touching them")
            return 1
        for name in ("one", "two"):
            subprocess.run(["pactl", "load-module", "module-null-sink", f"sink_name={name}", f"sink_properties=device.description={name.title()}"], check=True, **quiet)
        subprocess.run(["pactl", "load-module", "module-null-sink", "sink_name=mic", "media.class=Audio/Source/Virtual", "sink_properties=device.description=Mic"], check=True, **quiet)
        subprocess.run(["pactl", "set-default-sink", "one"], check=True)
        subprocess.run(["pactl", "set-default-source", "mic"], check=True)
        tone = os.path.join(os.environ["SOUND_TEST_DIR"], "tone.raw")
        with open(tone, "wb") as f:
            f.write(b"".join((9000 if i // 50 % 2 else -9000).to_bytes(2, "little", signed=True) * 2 for i in range(48000)) * 120)
        procs.append(subprocess.Popen(["pacat", "--client-name=tester", "--rate=48000", "--channels=2", "--format=s16le", "--raw", tone], **quiet))
        fake = os.path.join(os.environ["SOUND_TEST_DIR"], "bin")
        os.makedirs(fake)
        with open(os.path.join(fake, "notify-send"), "w") as f:
            f.write("#!/bin/sh\nexit 0\n")
        os.chmod(os.path.join(fake, "notify-send"), 0o755)
        os.environ["PATH"] = fake + os.pathsep + os.environ["PATH"]
        procs.append(subprocess.Popen(["parec", "--client-name=recorder", "-d", "mic", "--raw"], **quiet))
        time.sleep(0.6)
        child()
        print("ok    settings sound")
        return 0
    except AssertionError as e:
        print(f"FAIL  {e}")
        return 1
    finally:
        for p in reversed(procs):
            p.terminate()
        for p in procs:
            try:
                p.wait(timeout=4)
            except subprocess.TimeoutExpired:
                p.kill()


if __name__ == "__main__":
    sys.exit(main())
