import json, os, re, shutil, subprocess, sys, tempfile, time

DISPLAY = ":8"
HOME = os.path.expanduser("~")
CONFIG = os.path.join(HOME, ".config", "i3", "config")


def sh(*a, env=None, **kw):
    return subprocess.run(a, capture_output=True, text=True, env=env, **kw)


class Desk:
    def __init__(self, tmp):
        self.tmp = tmp
        self.sock = os.path.join(tmp, "i3.sock")
        run = os.path.join(tmp, "run")
        os.makedirs(run, mode=0o700)
        self.env = dict(os.environ, DISPLAY=DISPLAY, XDG_RUNTIME_DIR=run, I3SOCK=self.sock)
        self.procs = []

    def config(self):
        out = ["ipc-socket " + self.sock]
        for line in open(CONFIG).read().splitlines():
            s = line.strip()
            if re.match(r"^exec(_always)?\b", s) or s.startswith("ipc-socket"):
                continue
            line = re.sub(r"exec --no-startup-id ghostty\b.*", "exec --no-startup-id xterm", line)
            if not os.environ.get("E2E_ISOLATED"):
                line = re.sub(r"exec --no-startup-id (notify-send|\S*loka\S*)[^,]*", "nop", line)
            out.append(line)
        path = os.path.join(self.tmp, "i3.conf")
        open(path, "w").write("\n".join(out) + "\n")
        return path

    def start(self):
        if os.path.exists("/tmp/.X11-unix/X" + DISPLAY[1:]):
            raise AssertionError("display " + DISPLAY + " is taken")
        self.procs.append(subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1920x1080x24", "-nolisten", "tcp"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        time.sleep(1.0)
        self.log = open(os.path.join(self.tmp, "i3.log"), "w")
        self.procs.append(subprocess.Popen(["i3", "-c", self.config()], env=self.env, stdout=self.log, stderr=subprocess.STDOUT))
        self.until(lambda: os.path.exists(self.sock) and self.msg("get_version") is not None, "i3 answers on its socket")

    def stop(self):
        sh("i3-msg", "-s", self.sock, "exit", env=self.env)
        for p in reversed(self.procs):
            p.terminate()
            try:
                p.wait(3)
            except subprocess.TimeoutExpired:
                p.kill()

    def msg(self, t, *args):
        r = sh("i3-msg", "-s", self.sock, "-t", t, *args, env=self.env)
        try:
            return json.loads(r.stdout) if r.returncode == 0 else None
        except ValueError:
            return None

    def key(self, k, wait=0.6):
        sh("xdotool", "key", "--clearmodifiers", k, env=self.env)
        time.sleep(wait)

    def until(self, fn, what, timeout=6.0):
        end = time.time() + timeout
        last = None
        while time.time() < end:
            try:
                last = fn()
                if last:
                    return last
            except Exception as e:
                last = e
            time.sleep(0.2)
        raise AssertionError(what + " (last: " + repr(last)[:120] + ")")

    def windows(self):
        found = []

        def walk(n):
            if n.get("window") and n.get("type") == "con":
                found.append(n)
            for c in n.get("nodes", []) + n.get("floating_nodes", []):
                walk(c)
        walk(self.msg("get_tree") or {})
        return found

    def focused_ws(self):
        return next((w["num"] for w in self.msg("get_workspaces") or [] if w["focused"]), None)


def case(name):
    def wrap(fn):
        fn.case = name
        return fn
    return wrap


@case("i3 loads the real config with no errors")
def t_load(d):
    d.start()
    errs = [l for l in open(os.path.join(d.tmp, "i3.log")).read().splitlines() if "ERROR" in l]
    if errs:
        raise AssertionError(" / ".join(errs[:3]))


@case("Super+Return tiles two terminals with no gaps under the bar")
def t_tile(d):
    d.key("super+Return")
    d.until(lambda: len(d.windows()) == 1, "first terminal")
    d.key("super+Return")
    w = d.until(lambda: len(d.windows()) == 2 and d.windows(), "second terminal")
    rects = sorted((n["rect"] for n in w), key=lambda r: r["x"])
    if rects[0]["x"] != 0 or rects[0]["y"] != 28 or rects[0]["x"] + rects[0]["width"] != rects[1]["x"] or rects[1]["x"] + rects[1]["width"] != 1920:
        raise AssertionError("unexpected tiling: " + str([(r["x"], r["y"], r["width"], r["height"]) for r in rects]))


@case("focus, fullscreen, layout and workspace keys")
def t_keys(d):
    d.key("super+h")
    left = d.until(lambda: next((n for n in d.windows() if n["focused"]), None), "a focused window")
    if left["rect"]["x"] != 0:
        raise AssertionError("Super+h did not focus the left window")
    d.key("super+shift+f")
    d.until(lambda: any(n["fullscreen_mode"] == 1 for n in d.windows()), "Super+Shift+F fullscreen")
    d.key("super+shift+f")
    d.until(lambda: all(n["fullscreen_mode"] == 0 for n in d.windows()), "Super+Shift+F back")
    d.key("super+2")
    d.until(lambda: d.focused_ws() == 2, "Super+2 goes to workspace 2")
    d.key("super+1")
    d.until(lambda: d.focused_ws() == 1, "Super+1 comes back")


@case("Super+q closes windows")
def t_kill(d):
    while d.windows():
        n = len(d.windows())
        d.msg("command", "[con_id=" + str(d.windows()[0]["id"]) + "] focus")
        time.sleep(0.3)
        d.key("super+q")
        d.until(lambda: len(d.windows()) == n - 1, f"Super+q closes one of {n} windows")


@case("every launcher key opens rofi, Escape closes it")
def t_rofi(d):
    if not shutil.which("rofi"):
        print("      skip: rofi missing")
        return
    keys = [xkey(k) for m, k, c in bindings() if m == "default" and "rofi/scripts/launcher.sh" in c]
    bad = []
    for k in keys:
        d.key(k, wait=1.2)
        try:
            d.until(lambda: sh("xdotool", "search", "--onlyvisible", "--class", "rofi", env=d.env).stdout.strip(), k + " opens rofi", timeout=6)
            d.key("Escape", wait=0.6)
            d.until(lambda: not sh("xdotool", "search", "--onlyvisible", "--class", "rofi", env=d.env).stdout.strip(), k + ": Escape closes rofi")
        except AssertionError as e:
            bad.append(str(e))
            sh("pkill", "-f", "rofi -")
            time.sleep(0.5)
    print(f"      tried {len(keys)} launcher keys")
    if bad:
        raise AssertionError(" / ".join(bad))


def bindings():
    vars_, mode, out = {}, "default", []
    for line in open(CONFIG).read().splitlines():
        s = line.strip()
        m = re.match(r"set (\$\S+) (.+)", s)
        if m:
            vars_[m.group(1)] = m.group(2).strip().strip('"')
            continue
        m = re.match(r'mode (?:--pango_markup )?"?([^"{]+)"?\s*\{', s)
        if m:
            mode = vars_.get(m.group(1).strip(), m.group(1).strip())
            continue
        if s == "}":
            mode = "default"
            continue
        m = re.match(r"bindsym\s+((?:--\S+\s+)*)(\S+)\s+(.+)", s)
        if m:
            key = m.group(2)
            for k, v in sorted(vars_.items(), key=lambda kv: -len(kv[0])):
                key = key.replace(k, v)
            cmd = m.group(3)
            for k, v in sorted(vars_.items(), key=lambda kv: -len(kv[0])):
                cmd = cmd.replace(k, v)
            out.append((mode, key, cmd))
    return out


def xkey(key):
    names = {"mod4": "super", "mod1": "alt", "ctrl": "ctrl", "control": "ctrl", "shift": "shift"}
    parts = key.split("+")
    return "+".join([names.get(p.lower(), p) for p in parts[:-1]] + [parts[-1]])


@case("every window and workspace key reaches i3 and runs cleanly")
def t_all_keys(d):
    while len(d.windows()) < 2:
        d.key("super+Return", wait=1.0)
    d.until(lambda: len(d.windows()) >= 2, "two terminals to work on")
    log = os.path.join(d.tmp, "events.log")
    sub = subprocess.Popen(["i3-msg", "-s", d.sock, "-t", "subscribe", "-m", '["binding"]'], env=d.env, stdout=open(log, "w"), stderr=subprocess.DEVNULL)
    time.sleep(0.5)
    skip = ("exec", "kill", "restart", "exit", "mode ")
    tried, missed, errors = 0, [], []
    for mode, key, cmd in bindings():
        if mode != "default" or cmd.split()[0] in ("exec",) or any(cmd.startswith(s) for s in skip) or "exec " in cmd:
            continue
        before = len(open(os.path.join(d.tmp, "i3.log")).read().splitlines())
        n = len(open(log).read().splitlines())
        d.key(xkey(key), wait=0.25)
        tried += 1
        got = open(log).read().splitlines()[n:]
        want = cmd.split(",")[0].strip().replace('"', "")[:20]
        if not any(want in json.loads(g)["binding"]["command"].replace('"', "") for g in got if g.startswith("{")):
            missed.append(key)
        new = [l for l in open(os.path.join(d.tmp, "i3.log")).read().splitlines()[before:] if "ERROR" in l]
        if new:
            errors.append(key + ": " + new[0][-100:])
        if any(n["fullscreen_mode"] for n in d.windows()):
            d.msg("command", "fullscreen disable")
            d.msg("command", "floating disable")
    sub.terminate()
    d.msg("command", "workspace number 1")
    print(f"      pressed {tried} keys")
    if missed or errors:
        raise AssertionError(("not received: " + ", ".join(missed[:12]) if missed else "") + (" errors: " + " / ".join(errors[:5]) if errors else ""))


def shot(d):
    return subprocess.run(["import", "-window", "root", "-colorspace", "gray", "-resize", "480x270", "gray:-"], env=d.env, capture_output=True).stdout


def differs(a, b):
    if len(a) != len(b) or not a:
        return 1.0
    return sum(1 for x, y in zip(a, b) if abs(x - y) > 24) / len(a)


@case("loka keys open their panels, Escape closes them")
def t_loka(d):
    loka = os.environ.get("LOKA_BIN") or os.path.join(HOME, ".local", "bin", "loka")
    if not os.environ.get("E2E_ISOLATED") or not os.access(loka, os.X_OK):
        print("      skip: loka missing or session not isolated")
        return
    d.procs.append(subprocess.Popen([loka], env=dict(d.env, PATH=os.path.dirname(loka) + ":" + d.env["PATH"]), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
    time.sleep(4)
    base = shot(d)
    safe = ("controls", "notifications", "calendar", "powermenu", "clipboard")
    keys = [(xkey(k), c.split("loka-key")[1].split()[0]) for m, k, c in bindings() if m == "default" and "loka-key" in c]
    keys = [(k, f) for k, f in keys if f in safe]
    bad = []
    for k, f in keys:
        d.key(k, wait=1.5)
        keep = os.environ.get("E2E_SHOTS")
        if keep:
            subprocess.run(["import", "-window", "root", "-resize", "960x", os.path.join(keep, f + "-open.png")], env=d.env)
        if differs(base, shot(d)) < 0.002:
            bad.append(k + " (" + f + ") showed nothing")
        d.key("Escape", wait=1.0)
        if keep:
            subprocess.run(["import", "-window", "root", "-resize", "960x", os.path.join(keep, f + "-esc.png")], env=d.env)
        if differs(base, shot(d)) > 0.02:
            bad.append(k + " (" + f + ") did not close with Escape")
            d.key("Escape", wait=0.8)
    print(f"      tried {len(keys)} loka keys: " + ", ".join(f for _, f in keys))
    if bad:
        raise AssertionError(" / ".join(bad))


CASES = [t_load, t_tile, t_keys, t_all_keys, t_kill, t_rofi, t_loka]


def main():
    if not os.environ.get("E2E_ISOLATED") and shutil.which("dbus-run-session"):
        os.execvpe("dbus-run-session", ["dbus-run-session", "--", sys.executable, "-I", os.path.abspath(__file__)], dict(os.environ, E2E_ISOLATED="1"))
    for tool in ("Xvfb", "i3", "xdotool", "xterm"):
        if not shutil.which(tool):
            print("SKIP  " + tool + " missing")
            return 0
    tmp = tempfile.mkdtemp(prefix="desk-e2e-")
    d = Desk(tmp)
    failed = 0
    start = time.time()
    try:
        for fn in CASES:
            t = time.time()
            try:
                fn(d)
                print(f"ok    {fn.case}  ({time.time() - t:.1f}s)", flush=True)
            except Exception as e:
                failed += 1
                print(f"FAIL  {fn.case}\n      {e}", flush=True)
                if fn is t_load:
                    break
    finally:
        d.stop()
        for m in ("doc", "gvfs"):
            sh("fusermount3", "-uz", os.path.join(tmp, "run", m))
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"{len(CASES) - failed}/{len(CASES)} passed in {time.time() - start:.0f}s")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
