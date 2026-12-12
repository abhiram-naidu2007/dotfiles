#!/usr/bin/python3 -I
"""Settings, out of sight: every pane is built and shown on a private Xvfb and D-Bus, and any
Python error fails the test. NetworkManager and BlueZ are only read.
Run: make e2e (or python3 -I tests/desktop/settings_smoke.py)."""
import os, shutil, subprocess, sys, tempfile, time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CHILD = r'''
import sys, traceback
sys.path.insert(0, sys.argv[1])
errors = []
sys.excepthook = lambda *e: errors.append("".join(traceback.format_exception(*e)))
import loka_settings.app as m
from gi.repository import GLib

app = m.App()
shown = []

def walk():
    win = app.win
    for p in m.PANES:
        win.show_pane(p.id)
        ctx = GLib.MainContext.default()
        for _ in range(40):
            ctx.iteration(False)
        shown.append(p.id)
    app.quit()
    return False

GLib.timeout_add(800, walk)
app.run([sys.argv[0], "wifi"])
print("shown", " ".join(shown))
if errors or len(shown) != len(m.PANES):
    print("\n".join(errors) or "not every pane was shown", file=sys.stderr)
    sys.exit(1)
'''


def main():
    if not shutil.which("Xvfb"):
        print("skip  settings: Xvfb not installed")
        return 0
    disp = ":97"
    xvfb = subprocess.Popen(["Xvfb", disp, "-screen", "0", "1280x800x24", "-nolisten", "tcp"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    tmp = tempfile.mkdtemp(prefix="settings-smoke-")
    try:
        time.sleep(0.5)
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "NIRI_SOCKET", "DBUS_SESSION_BUS_ADDRESS")}
        env.update(DISPLAY=disp, GDK_BACKEND="x11", GTK_A11Y="none", NO_AT_BRIDGE="1", XDG_RUNTIME_DIR=tmp,
                   PYTHONDONTWRITEBYTECODE="1")
        os.chmod(tmp, 0o700)
        lib = os.path.join(REPO, "home", "desk", ".local", "lib")
        r = subprocess.run(["dbus-run-session", "--", "/usr/bin/python3", "-I", "-c", CHILD, lib], env=env,
                           capture_output=True, text=True, timeout=90)
        err = r.stderr[r.stderr.find("Traceback"):] if "Traceback" in r.stderr else r.stderr
        noise = [l for l in err.splitlines() if l.strip() and "WARNING" not in l and "dbus-daemon" not in l and "MESA" not in l]
        if r.returncode:
            print("FAIL  settings panes\n      " + "\n      ".join(noise[-30:] or [r.stdout[-500:]]))
            return 1
        print(f"ok    settings: every pane builds ({r.stdout.split('shown', 1)[-1].strip()})")
        return 0
    finally:
        xvfb.terminate()
        xvfb.wait(timeout=5)
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
