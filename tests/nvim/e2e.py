import json, os, re, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
SOCK_NAME = "e2e"
results = []


def sh(*a, **kw):
    try:
        return subprocess.run(a, capture_output=True, text=True, timeout=5, **kw)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(a, 124, "", "timeout")


class Nvim:
    def __init__(self, work, state):
        self.work, self.state = work, state
        self.sock = os.path.join(work, ".nvim.sock")
        self.env = dict(os.environ, XDG_STATE_HOME=state, TERM="xterm-256color")

    def start(self, *files):
        sh("tmux", "-L", SOCK_NAME, "kill-server")
        cmd = "nvim --listen " + self.sock + " " + " ".join(files)
        subprocess.run(["tmux", "-L", SOCK_NAME, "new-session", "-d", "-s", "t", "-x", "180", "-y", "50", "-c", self.work, cmd], env=self.env, check=True)
        self.until("1", "nvim started", timeout=10)
        time.sleep(1.0)

    def stop(self):
        # quit nvim first and wait: killed with its terminal, it still writes its shada into
        # the test's folder after that folder is gone, and leaves it behind in /tmp
        self.expr("execute('qall!')")
        for _ in range(30):
            if sh("nvim", "--headless", "--server", self.sock, "--remote-expr", "1", env=self.env).returncode != 0:
                break
            time.sleep(0.1)
        sh("tmux", "-L", SOCK_NAME, "kill-server")

    def expr(self, e):
        r = sh("nvim", "--headless", "--server", self.sock, "--remote-expr", e, env=self.env)
        return r.stdout.rstrip("\n") if r.returncode == 0 else None

    def lua(self, code):
        return self.expr("luaeval(" + json.dumps(code) + ")")

    def keys(self, *k, wait=0.4):
        for key in k:
            subprocess.run(["tmux", "-L", SOCK_NAME, "send-keys", "-t", "t", key])
            time.sleep(0.12)
        time.sleep(wait)

    def type(self, s, wait=0.3):
        subprocess.run(["tmux", "-L", SOCK_NAME, "send-keys", "-t", "t", "-l", s])
        time.sleep(wait)

    def screen(self):
        return sh("tmux", "-L", SOCK_NAME, "capture-pane", "-pt", "t").stdout

    def until(self, e, what, want="1", timeout=8.0, lua=False):
        end = time.time() + timeout
        got = None
        while time.time() < end:
            got = self.lua(e) if lua else self.expr(e)
            if got == want:
                return True
            time.sleep(0.25)
        raise AssertionError(what + ": wanted " + repr(want) + ", got " + repr(got))

    def check(self, e, want, what, lua=False, timeout=6.0):
        self.until(e, what, want=want, timeout=timeout, lua=lua)

    def line(self, n):
        return self.expr("getline(" + str(n) + ")")


def case(name):
    def wrap(fn):
        fn.case = name
        return fn
    return wrap


@case("starts clean: no errors, LSP attaches")
def t_start(v):
    v.start("hello.py")
    v.check("v:errmsg", "", "v:errmsg after start")
    v.check("#vim.lsp.get_clients({ bufnr = 0 }) > 0", "true", "python LSP attached", lua=True, timeout=15)


@case("text objects, surround, macro, split/join")
def t_edit(v):
    v.keys("g", "g", "j")
    v.keys("c", "i", '"')
    v.type("hi ")
    v.keys("Escape")
    v.check("getline(2)", '    return "hi " + name', "ci\"")
    v.keys("/", wait=0.1); v.type("names"); v.keys("Enter")
    v.keys("y", "s", "i", "w", '"')
    v.check("getline(5)", '"names" = ["ash", "misty", "brock"]', "ysiw\"")
    v.keys("d", "s", '"')
    v.check("getline(5)", 'names = ["ash", "misty", "brock"]', "ds\"")
    v.keys("f", "[", "g", "S", wait=0.8)
    v.check("line('$')", "11", "gS splits the list")
    v.keys("/", wait=0.1); v.type("ash"); v.keys("Enter")
    v.keys("q", "a", "~", "j", "^", "l", "q", "2", "@", "a", wait=0.6)
    v.check("getline(6) .. getline(7) .. getline(8)", '    "Ash",    "Misty",    "Brock"', "macro over three lines")
    v.check("reg_recording()", "", "macro recording ended")
    v.keys("g", "S", wait=0.8)
    v.check("getline(5)", 'names = ["Ash", "Misty", "Brock"]', "gS joins the list")
    v.keys(":", wait=0.1)
    v.type("e!")
    v.keys("Enter", wait=0.5)
    v.check("getline(2)", '    return "hello " + name', "file back to its saved state")


@case("Space r runs again with fresh output")
def t_run(v):
    v.keys("Space", "r", wait=0.5)
    v.check("join(getbufline(bufnr('%'), 1, '$'), '|') =~# 'hello ash' ? 1 : 0", "1", "first run output", timeout=10)
    v.keys("q", wait=0.5)
    v.check("&filetype", "python", "q closes the run terminal")
    v.keys("/", wait=0.1); v.type('"hello '); v.keys("Enter")
    v.keys("c", "i", '"'); v.type("yo "); v.keys("Escape")
    v.keys("Space", "r", wait=0.5)
    v.check("join(getbufline(bufnr('%'), 1, '$'), '|') =~# 'yo ash' ? 1 : 0", "1", "second run shows the new output", timeout=10)
    v.keys("q", wait=0.5)


@case("throwaway windows close with q")
def t_close(v):
    for keys, ft in ((("Space", "U"), "nvim-undotree"), (("Space", "e"), "snacks_picker_list")):
        v.keys(*keys, wait=1.5)
        v.check("&filetype", ft, " ".join(keys) + " opens " + ft)
        v.keys("q", wait=0.6)
        v.check("&filetype", "python", "q closes " + ft)
        v.check("reg_recording()", "", "q did not start a macro in " + ft)
    v.keys("-", wait=1.0)
    v.check("&filetype", "oil", "- opens oil")
    v.keys("q", wait=0.6)
    v.check("&filetype", "python", "q closes oil")


@case("tests: run, read output, close it")
def t_tests(v):
    v.keys(":", wait=0.1); v.type("e test_stats.py"); v.keys("Enter", wait=1.0)
    v.keys("Space", "T", "f")
    v.check("#vim.diagnostic.get(0) > 0", "true", "failing test shows a diagnostic", lua=True, timeout=30)
    v.keys("G", "Space", "T", "o", wait=1.5)
    v.check("&filetype", "neotest-output", "Space T o opens output")
    v.keys("q", wait=0.6)
    v.check("&filetype", "python", "q closes test output")
    v.check("reg_recording()", "", "q did not start a macro in test output")


@case("debugger stops at a breakpoint in C")
def t_dap(v):
    v.keys(":", wait=0.1); v.type("e bag.c"); v.keys("Enter", wait=1.5)
    v.check("#vim.lsp.get_clients({ bufnr = 0 }) > 0", "true", "clangd attached", lua=True, timeout=15)
    v.keys("/", wait=0.1); v.type("sum +="); v.keys("Enter")
    v.keys("Space", "d", "b", "F5", wait=1.5)
    v.keys("Enter")
    v.check("require('dap').session() ~= nil and require('dap').session().stopped_thread_id ~= nil", "true", "stopped at breakpoint", lua=True, timeout=20)
    v.keys("F10", wait=1.0)
    v.keys("S-F5", wait=1.5)
    v.check("require('dap').session() == nil", "true", "Shift+F5 stops the debugger", lua=True)
    v.keys(":", wait=0.1); v.type("e bag.c"); v.keys("Enter", wait=0.5)


@case("git: diffview, lazygit")
def t_git(v):
    v.keys(":", wait=0.1); v.type("e hello.py"); v.keys("Enter", wait=0.5)
    v.keys("Space", "w", wait=0.5)
    v.keys("Space", "g", "v", wait=2.5)
    v.check("tabpagenr('$')", "2", "Space g v opens a diff tab")
    v.keys("Space", "g", "q", wait=1.0)
    v.check("tabpagenr('$')", "1", "Space g q closes it")
    v.keys("Space", "g", "g", wait=2.5)
    v.check("&buftype", "terminal", "Space g g opens lazygit")
    v.keys("q", wait=1.5)
    v.check("&buftype", "", "q quits lazygit")


@case("finishes clean: no errors, no stuck macro")
def t_end(v):
    msgs = v.expr("execute('messages')") or ""
    errs = [l for l in msgs.splitlines() if re.match(r"^E\d+:", l) or "Error" in l]
    if errs:
        raise AssertionError("errors in :messages: " + " / ".join(errs[:5]))
    v.check("reg_recording()", "", "no macro recording at the end")


CASES = [t_start, t_edit, t_run, t_close, t_tests, t_dap, t_git, t_end]


def main():
    if not shutil.which("tmux"):
        print("SKIP  tmux missing"); return 0
    root = tempfile.mkdtemp(prefix="nvim-e2e-")
    work, state = os.path.join(root, "demo"), os.path.join(root, "state")
    shutil.copytree(os.path.join(HERE, "fixture"), work)
    os.makedirs(os.path.join(state, "lazygit"))
    open(os.path.join(state, "lazygit", "state.yml"), "w").write("startuppopupversion: 99\n")
    venv = sh("uv", "venv", "-q", os.path.join(work, ".venv"))
    if venv.returncode == 0:
        pip = ["uv", "pip", "install", "-q", "--python", os.path.join(work, ".venv", "bin", "python"), "pytest"]
        if sh(*pip, "--offline").returncode != 0:
            subprocess.run(pip, capture_output=True, timeout=60)
    open(os.path.join(work, ".gitignore"), "w").write(".venv/\n__pycache__/\n.pytest_cache/\n.nvim.sock\n.gitignore\n")
    for g in (["init", "-q"], ["add", "-A"], ["-c", "user.name=e2e", "-c", "user.email=e2e@localhost", "commit", "-qm", "fixture"]):
        sh("git", *g, cwd=work)
    v = Nvim(work, state)
    failed = 0
    start = time.time()
    for fn in CASES:
        t = time.time()
        try:
            fn(v)
            print(f"ok    {fn.case}  ({time.time() - t:.1f}s)", flush=True)
        except Exception as e:
            failed += 1
            print(f"FAIL  {fn.case}\n      {e}", flush=True)
            tail = [l for l in v.screen().splitlines() if l.strip()][-6:]
            for l in tail:
                print("      | " + l.rstrip()[:150])
            if fn is t_start:
                break
    v.stop()
    shutil.rmtree(root, ignore_errors=True)
    print(f"{len(CASES) - failed}/{len(CASES)} passed in {time.time() - start:.0f}s")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
