#!/usr/bin/python3 -I
"""niri end to end, out of sight: the real config.kdl (startup lines removed, so nothing reaches
the live desktop's services) in a nested niri on its own Xvfb, its own runtime dir and D-Bus.
Checks: the config parses, loka draws its layers and answers, niri-fill
tiles 1 window to 100 % and 2 to halves, fullscreen and close work.
Run: make e2e (or python3 -I tests/desktop/niri_e2e.py). It builds and tests this checkout's loka and niri-fill; LOKA_BIN=path tests another loka.
"""
import glob, json, os, re, shutil, subprocess, sys, tempfile, time

HOME = os.path.expanduser("~")
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
REAL_CFG = os.path.join(REPO, "home", "niri", ".config", "niri", "config.kdl")


def sh(*a, **kw):
    try:
        return subprocess.run(a, capture_output=True, text=True, timeout=6, **kw)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(a, 124, "", "timeout")


def until(fn, what, timeout=8.0):
    end = time.time() + timeout
    last = None
    while time.time() < end:
        try:
            v = fn()
            if v:
                return v
        except Exception as e:
            last = e
        time.sleep(0.15)
    raise AssertionError(f"{what} (last: {last!r})")


def niri_msg(env, *args):
    r = sh("niri", "msg", "-j", *args, env=env)
    return json.loads(r.stdout) if r.returncode == 0 and r.stdout.strip() else None


def loka_build():
    """The loka of this checkout, built now if its source changed (cargo does nothing otherwise),
    so the test never runs an older installed copy. Same flags as install.sh build."""
    shell = os.path.join(REPO, "src", "loka", "shell")
    env = dict(os.environ)
    env.setdefault("RUSTFLAGS", "-C target-cpu=native")
    r = subprocess.run(["nice", "cargo", "build", "--release", "--quiet", "--manifest-path", os.path.join(shell, "Cargo.toml")],
                       env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    if r.returncode:
        sys.exit("FAIL  loka does not build:\n" + r.stderr[-2000:])
    return os.path.join(shell, "target", "release", "loka")


def main():
    if not os.environ.get("NIRI_E2E_ISOLATED") and shutil.which("dbus-run-session"):
        os.execvpe(
            "dbus-run-session",
            ["dbus-run-session", "--", sys.executable, "-I", os.path.abspath(__file__)],
            dict(os.environ, NIRI_E2E_ISOLATED="1"),
        )
    for tool in ("niri", "Xvfb", "xwayland-satellite", "xterm"):
        if not shutil.which(tool):
            print(f"SKIP  {tool} missing")
            return 0

    tmp = tempfile.mkdtemp(prefix="niri-e2e-")
    procs = []
    start = time.time()
    failed = 0
    try:
        r = sh("niri", "validate", "-c", REAL_CFG)
        if r.returncode != 0:
            raise AssertionError("real config invalid: " + r.stderr.strip())
        print("ok    niri validates real config.kdl", flush=True)

        # Strip autostart lines so the isolated compositor doesn't launch desktop services/apps
        cfg = os.path.join(tmp, "config.kdl")
        text = open(REAL_CFG).read()
        text = re.sub(r'^\s*spawn-(?:sh-)?at-startup\b.*$', '', text, flags=re.MULTILINE)
        open(cfg, "w").write(text)

        # a free display number, chosen by Xvfb itself (a fixed one may be taken)
        rfd, wfd = os.pipe()
        xvfb = subprocess.Popen(["Xvfb", "-displayfd", str(wfd), "-screen", "0", "1280x800x24", "-nolisten", "tcp"],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, pass_fds=(wfd,))
        procs.append(xvfb)
        os.close(wfd)
        with os.fdopen(rfd) as f:
            xvfb_disp = ":" + f.readline().strip()
        if xvfb_disp == ":":
            raise AssertionError("Xvfb did not start")
        env = dict(os.environ, DISPLAY=xvfb_disp, XDG_RUNTIME_DIR=tmp, XDG_CONFIG_HOME=tmp, XDG_STATE_HOME=tmp, XDG_CACHE_HOME=os.path.join(tmp, "cache"))
        os.makedirs(env["XDG_CACHE_HOME"], exist_ok=True)
        # run from inside the live niri session: the nested niri must open a window on Xvfb, never
        # talk to the live compositor
        for k in ("WAYLAND_DISPLAY", "WAYLAND_SOCKET", "NIRI_SOCKET", "SWAYSOCK", "I3SOCK"):
            env.pop(k, None)

        niri_log = open(os.path.join(tmp, "niri.log"), "w")
        niri = subprocess.Popen(["niri", "-c", cfg], env=env, stdout=niri_log, stderr=subprocess.STDOUT)
        procs.append(niri)

        sock = until(lambda: next(iter(glob.glob(os.path.join(tmp, "niri.*.sock"))), None), "niri IPC socket", timeout=10)
        wl_disp = os.path.basename(sock).split(".")[1]
        env["NIRI_SOCKET"] = sock
        env["WAYLAND_DISPLAY"] = wl_disp
        env["XDG_SESSION_TYPE"] = "wayland"

        # Find the XWayland DISPLAY opened by niri's xwayland-satellite
        def xws_disp():
            for line in open(os.path.join(tmp, "niri.log")):
                m = re.search(r"listening on X11 socket: (:\d+)", line)
                if m:
                    return m.group(1)
            return None

        x11_disp = until(xws_disp, "xwayland-satellite DISPLAY", timeout=10)
        print(f"ok    niri nested started ({wl_disp}, xwayland {x11_disp})", flush=True)

        # Start niri-fill and loka
        nfill = os.path.join(REPO, "home", "rice", ".local", "bin", "niri-fill")
        loka = os.environ.get("LOKA_BIN") or loka_build()
        if os.access(nfill, os.X_OK):
            procs.append(subprocess.Popen([nfill], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        if os.access(loka, os.X_OK):
            procs.append(subprocess.Popen([loka], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
            layers = until(lambda: (lambda ls: ls if any(x.get("namespace") == "loka" for x in ls or []) else None)(niri_msg(env, "layers")), "loka layer surfaces", timeout=10)
            ns = sorted({x.get("namespace") for x in layers})
            assert "loka" in ns and "loka-island" in ns, f"missing loka layers: {ns}"
            for msg in ("controls", "powermenu", "close"):
                rc = sh(loka, "msg", msg, env=env).returncode
                assert rc == 0, f"loka msg {msg} failed: {rc}"
                time.sleep(0.2)
            print(f"ok    loka layers + IPC ({', '.join(ns)})", flush=True)

        # Launch windows through xwayland-satellite and verify niri-fill 100% -> 50%/50% tiling
        wenv = dict(env, DISPLAY=x11_disp)
        procs.append(subprocess.Popen(["xterm"], env=wenv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        w1 = until(lambda: (lambda ws: ws if len(ws or []) == 1 and (ws[0]["layout"]["window_size"][0] >= 1200) else None)(niri_msg(env, "windows")), "single window fills screen", timeout=10)
        procs.append(subprocess.Popen(["xterm"], env=wenv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        w2 = until(lambda: (lambda ws: ws if len(ws or []) == 2 and all(w["layout"]["window_size"][0] <= 700 for w in ws) else None)(niri_msg(env, "windows")), "two windows split 50/50", timeout=10)
        widths = sorted(w["layout"]["window_size"][0] for w in w2)
        print(f"ok    niri-fill tiles 1->100% ({w1[0]['layout']['window_size'][0]}px) and 2->50/50 ({widths})", flush=True)

        # Fullscreen + close
        assert sh("niri", "msg", "action", "fullscreen-window", env=env).returncode == 0
        until(lambda: any(w["layout"]["window_size"] == [1280, 800] for w in niri_msg(env, "windows") or []), "fullscreen 1280x800", timeout=5)
        assert sh("niri", "msg", "action", "fullscreen-window", env=env).returncode == 0
        assert sh("niri", "msg", "action", "close-window", env=env).returncode == 0
        until(lambda: len(niri_msg(env, "windows") or []) == 1, "close-window removes window", timeout=5)
        print("ok    niri fullscreen + close-window", flush=True)

        # The one recorder (loka's REC button and Super+Ctrl+R): record, pause, resume, stop, and
        # the parts come back as one video. Its state and the video stay in this test's folders.
        # A nested niri cannot hand frames to wf-recorder (no output size, older dmabuf), so a
        # stand-in films a test pattern with ffmpeg until it gets SIGINT, as wf-recorder does.
        rec = os.path.join(REPO, "src", "loka", "scripts", "record.sh")
        vids = os.path.join(tmp, "videos")
        fake = os.path.join(tmp, "bin")
        os.makedirs(fake)
        with open(os.path.join(fake, "wf-recorder"), "w") as fh:
            fh.write('#!/bin/bash\nwhile [ $# -gt 0 ]; do [ "$1" = -f ] && f=$2; shift; done\n'
                     'exec ffmpeg -v error -re -f lavfi -i testsrc=size=320x240:rate=30 -c:v libx264 -preset ultrafast -y "$f"\n')
        os.chmod(os.path.join(fake, "wf-recorder"), 0o755)
        renv = dict(env, PATH=fake + os.pathsep + env.get("PATH", ""))
        r = sh(rec, "start", "30", vids, "0", "0", "none", "", env=renv)
        assert r.returncode == 0, f"record.sh start: {r.stderr.strip()[-300:]}"
        time.sleep(1.5)
        assert sh(rec, "status", env=renv).stdout.startswith("rec|"), "not recording"
        assert sh(rec, "pause", env=renv).returncode == 0
        assert sh(rec, "status", env=renv).stdout.startswith("paused|"), "not paused"
        assert sh(rec, "pause", env=renv).returncode == 0
        time.sleep(1.2)
        f = sh(rec, "stop", env=renv).stdout.strip().splitlines()[-1]
        dur = float(sh("ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", f).stdout.strip() or 0)
        assert 1.8 <= dur <= 6, f"recording is {dur:.1f} s long (2.7 s were filmed)"
        assert not glob.glob(os.path.join(vids, "*.part*")), "parts left behind"
        assert sh(rec, "status", env=renv).stdout.strip() == "idle"
        print(f"ok    recorder: record, pause, resume, stop -> one {dur:.1f} s video", flush=True)
    except Exception as e:
        failed = 1
        print(f"FAIL  {e}", flush=True)
        try:
            print("      niri log: " + "\n      ".join([l for l in open(os.path.join(tmp, "niri.log")).read().splitlines() if "ERROR" in l or "panicked" in l or "Error" in l][-6:]), flush=True)
        except OSError:
            pass
    finally:
        # niri's own children first (xwayland-satellite): stopped after niri, they lose their
        # compositor, panic and log that to the user's journal as an error
        for pid in os.listdir("/proc"):
            try:
                if pid.isdigit() and f"XDG_RUNTIME_DIR={tmp}".encode() in open(f"/proc/{pid}/environ", "rb").read().split(b"\0"):
                    if open(f"/proc/{pid}/comm").read().startswith("xwayland-sat"):
                        os.kill(int(pid), 15)
            except OSError:
                pass
        time.sleep(0.3)
        for p in reversed(procs):
            if p.poll() is None:
                p.terminate()
        for p in reversed(procs):
            try:
                p.wait(timeout=3)
            except Exception:
                p.kill()
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"niri e2e finished in {time.time() - start:.1f}s")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
