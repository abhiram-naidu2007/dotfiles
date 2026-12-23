#!/usr/bin/env python3
import ctypes
import ctypes.util
import glob
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CONFIG = os.path.join(REPO, "home/niri/.config/niri/config.kdl")
MODS = {"Mod": "Super_L", "Super": "Super_L", "Shift": "Shift_L", "Ctrl": "Control_L", "Alt": "Alt_L"}
KEYS = {"BracketLeft": "bracketleft", "BracketRight": "bracketright", "Slash": "slash", "Comma": "comma",
        "Period": "period", "Space": "space", "Grave": "grave", "Semicolon": "semicolon"}
BIND = re.compile(r"^    ([A-Za-z0-9_+]+)\s+(.*?)\{\s*(.*?);\s*\}\s*$")


def binds(text):
    out, inside = [], False
    for line in text.splitlines():
        if line.startswith("binds {"):
            inside = True
        elif inside and line.startswith("}"):
            break
        elif inside:
            m = BIND.match(line)
            if m:
                out.append((m[1], m[3]))
    return out


def sh(*argv, env=None):
    return subprocess.run(argv, env=env, capture_output=True, text=True, check=False)


class Keyboard:
    """Real key events for the nested niri, through the X server it runs on."""

    def __init__(self, display):
        self.x = ctypes.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
        self.t = ctypes.CDLL(ctypes.util.find_library("Xtst") or "libXtst.so.6")
        self.x.XOpenDisplay.restype = ctypes.c_void_p
        self.x.XStringToKeysym.restype = ctypes.c_ulong
        self.x.XDefaultRootWindow.restype = ctypes.c_ulong
        self.d = ctypes.c_void_p(self.x.XOpenDisplay(display.encode()))
        root = ctypes.c_ulong(self.x.XDefaultRootWindow(self.d))
        a, b, n = ctypes.c_ulong(), ctypes.c_ulong(), ctypes.c_uint()
        kids = ctypes.POINTER(ctypes.c_ulong)()
        self.x.XQueryTree(self.d, root, ctypes.byref(a), ctypes.byref(b), ctypes.byref(kids), ctypes.byref(n))
        for i in range(n.value):
            self.x.XSetInputFocus(self.d, ctypes.c_ulong(kids[i]), 1, 0)
        self.x.XSync(self.d, 0)

    def code(self, name):
        sym = self.x.XStringToKeysym(name.encode())
        return self.x.XKeysymToKeycode(self.d, ctypes.c_ulong(sym)) if sym else 0

    def press(self, combo):
        *mods, key = combo.split("+")
        codes = [self.code(MODS[m]) for m in mods]
        codes.append(self.code(KEYS.get(key, key.lower() if len(key) == 1 else key)))
        if 0 in codes:
            return False
        for c in codes:
            self.t.XTestFakeKeyEvent(self.d, c, 1, 0)
        for c in reversed(codes):
            self.t.XTestFakeKeyEvent(self.d, c, 0, 0)
        self.x.XSync(self.d, 0)
        return True


def session(text, tmp, procs):
    cfg = os.path.join(tmp, "config.kdl")
    text = re.sub(r"^\s*spawn-(?:sh-)?at-startup\b.*$", "", text, flags=re.MULTILINE)
    text = text.replace("input {", 'input {\n    mod-key-nested "Super"', 1)
    text = re.sub(r'^include optional=true "~/.config/niri/input.kdl"$', "", text, flags=re.MULTILINE)
    with open(cfg, "w") as f:
        f.write(text)
    r = sh("niri", "validate", "-c", cfg)
    if r.returncode:
        sys.exit("FAIL  config: " + r.stderr[-800:])
    rfd, wfd = os.pipe()
    procs.append(subprocess.Popen(["Xvfb", "-displayfd", str(wfd), "-screen", "0", "1280x800x24", "-nolisten", "tcp"],
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, pass_fds=(wfd,)))
    os.close(wfd)
    with os.fdopen(rfd) as f:
        display = ":" + f.readline().strip()
    env = dict(os.environ, DISPLAY=display, XDG_RUNTIME_DIR=tmp, XDG_STATE_HOME=tmp + "/state",
               GIT_SSH_COMMAND="/bin/false", ATUIN_DB_PATH=tmp + "/atuin.db")
    for k in ("WAYLAND_DISPLAY", "WAYLAND_SOCKET", "NIRI_SOCKET", "SSH_AUTH_SOCK", "TMUX"):
        env.pop(k, None)
    with open(tmp + "/niri.log", "w") as log:
        procs.append(subprocess.Popen(["niri", "-c", cfg], env=env, stdout=log, stderr=subprocess.STDOUT))
    for _ in range(100):
        socks = glob.glob(tmp + "/niri.*.sock")
        if socks:
            break
        time.sleep(0.1)
    else:
        sys.exit("FAIL  niri did not start")
    env["NIRI_SOCKET"] = socks[0]
    env["WAYLAND_DISPLAY"] = os.path.basename(socks[0]).split(".")[1]
    time.sleep(1)
    return env, Keyboard(display)


def stop(procs):
    for p in reversed(procs):
        p.terminate()
    for p in procs:
        try:
            p.wait(3)
        except subprocess.TimeoutExpired:
            p.kill()


def delivery(text):
    tmp, procs, bad, skipped = tempfile.mkdtemp(prefix="keys-"), [], [], []
    log = tmp + "/pressed"
    out = []
    inside = False
    for line in text.splitlines():
        inside = inside or line.startswith("binds {")
        m = BIND.match(line) if inside else None
        out.append(f'    {m[1]} {{ spawn "sh" "-c" "echo {m[1]} >> {log}"; }}' if m else line)
    try:
        _, keyboard = session("\n".join(out), tmp, procs)
        todo = [c for c, _ in binds(text) if "Wheel" not in c]
        for combo in todo:
            before = os.path.getsize(log) if os.path.exists(log) else 0
            if not keyboard.press(combo):
                skipped.append(combo)
                continue
            got = ""
            for _ in range(40):
                time.sleep(0.02)
                if os.path.exists(log) and os.path.getsize(log) > before:
                    with open(log) as f:
                        f.seek(before)
                        got = f.read().strip()
                    break
            if got != combo:
                bad.append((combo, got or "nothing"))
        print(f"{'FAIL' if bad else 'ok  '}  {len(todo) - len(bad) - len(skipped)} of {len(todo) - len(skipped)} shortcuts reach their action")
        if skipped:
            print("      this X keyboard has no key for: " + ", ".join(skipped))
        for combo, got in bad:
            print(f"      {combo}: got {got}")
    finally:
        stop(procs)
        shutil.rmtree(tmp, ignore_errors=True)
    return len(bad)


def main():
    if not os.environ.get("KEYS_E2E_ISOLATED") and shutil.which("dbus-run-session"):
        os.execvpe("dbus-run-session", ["dbus-run-session", "--", sys.executable, "-I", os.path.abspath(__file__)],
                   dict(os.environ, KEYS_E2E_ISOLATED="1"))
    for tool in ("niri", "Xvfb"):
        if not shutil.which(tool):
            print(f"SKIP  {tool} missing")
            return 0
    with open(CONFIG) as f:
        text = f.read()
    combos = [c for c, _ in binds(text)]
    twice = sorted({c for c in combos if combos.count(c) > 1})
    print(f"{'FAIL' if twice else 'ok  '}  no shortcut is defined twice {twice or ''}")
    return 1 if delivery(text) or twice else 0


if __name__ == "__main__":
    sys.exit(main())
