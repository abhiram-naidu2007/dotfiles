// Hints: a letter (or two) on every clickable thing in view. Type it to click; Shift opens links
// in a new tab; Backspace undoes a letter; Esc or a second Alt+J closes. Injected on demand only.
(() => {
  const old = document.getElementById("__rice_hints");
  if (old) { old.__close(); return; }

  const ALPHABET = "asdfjklghqweruiopzxcvbnmty";        // home row first, as in hop
  const SEL = [
    "a[href]", "button", "input:not([type=hidden])", "select", "textarea", "summary", "label[for]",
    "[role=button]", "[role=link]", "[role=tab]", "[role=menuitem]", "[role=checkbox]", "[role=radio]",
    "[role=option]", "[role=switch]", "[role=treeitem]", "[contenteditable=''], [contenteditable=true]",
    "[onclick]", "[tabindex]:not([tabindex='-1'])"
  ].join(",");
  const vw = innerWidth, vh = innerHeight;

  // visible, in the viewport, and not covered by something else at its centre
  const seen = new Set(), targets = [];
  for (const el of document.querySelectorAll(SEL)) {
    if (el.disabled) continue;
    const r = el.getClientRects()[0];
    if (!r || r.width < 3 || r.height < 3 || r.bottom < 0 || r.right < 0 || r.top > vh || r.left > vw) continue;
    const x = Math.min(Math.max(r.left + Math.min(r.width / 2, 12), 0), vw - 1);
    const y = Math.min(Math.max(r.top + r.height / 2, 0), vh - 1);
    const hit = document.elementFromPoint(x, y);
    if (!hit || !(hit === el || el.contains(hit) || hit.contains(el))) continue;
    const key = Math.round(r.left / 4) + "," + Math.round(r.top / 4);   // one hint per spot
    if (seen.has(key)) continue;
    seen.add(key);
    targets.push({ el, x: r.left, y: r.top });
  }
  if (!targets.length) return;

  // labels: one letter when 26 or fewer, else two (all the same length, so none is a prefix)
  const n = targets.length, A = ALPHABET.length;
  const two = n > A;
  targets.slice(0, A * A).forEach((t, i) => {
    t.label = two ? ALPHABET[Math.floor(i / A)] + ALPHABET[i % A] : ALPHABET[i];
  });

  const host = document.createElement("div");
  host.id = "__rice_hints";
  host.style.cssText = "all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none";
  const root = host.attachShadow({ mode: "closed" });
  const style = document.createElement("style");
  style.textContent = `
    span{position:fixed;font:600 12px/1 "JetBrains Mono","Inter",monospace;padding:2px 4px;border-radius:5px;
      background:#15192a;color:#f5e9da;border:1px solid #f0a36b;box-shadow:0 2px 6px #0008;text-transform:uppercase;
      letter-spacing:.5px;white-space:nowrap}
    span b{color:#f0a36b80;font-weight:600}`;
  root.appendChild(style);
  for (const t of targets) {
    if (!t.label) continue;
    const s = document.createElement("span");
    s.style.left = Math.max(0, t.x - 2) + "px";
    s.style.top = Math.max(0, t.y - 2) + "px";
    s.textContent = t.label;
    t.span = s;
    root.appendChild(s);
  }
  document.documentElement.appendChild(host);

  let typed = "";
  const draw = () => {
    for (const t of targets) {
      if (!t.span) continue;
      const on = t.label.startsWith(typed);
      t.span.style.display = on ? "" : "none";
      if (on) {                                   // DOM nodes, not innerHTML: pages with Trusted Types refuse it
        const b = document.createElement("b");
        b.textContent = typed;
        t.span.replaceChildren(b, t.label.slice(typed.length));
      }
    }
  };
  const close = () => {
    removeEventListener("keydown", onKey, true);
    removeEventListener("scroll", close, true);
    removeEventListener("blur", close, true);
    host.remove();
  };
  host.__close = close;

  const act = (t, newTab) => {
    close();
    const el = t.el;
    if (newTab && el.href) { chrome.runtime.sendMessage({ open: el.href }); return; }
    const tag = el.tagName;
    const field = tag === "TEXTAREA" || tag === "SELECT" || el.isContentEditable ||
      (tag === "INPUT" && !/^(button|submit|reset|checkbox|radio|image|file|color|range)$/i.test(el.type));
    el.focus({ preventScroll: true });
    if (!field) el.click();
  };

  function onKey(e) {
    e.preventDefault();
    e.stopImmediatePropagation();
    if (e.key === "Escape" || (e.altKey && e.key.toLowerCase() === "j")) return close();
    if (e.key === "Backspace") { typed = typed.slice(0, -1); return draw(); }
    const k = e.key.toLowerCase();
    if (k.length !== 1 || !ALPHABET.includes(k)) return;
    const next = typed + k;
    const hits = targets.filter(t => t.label && t.label.startsWith(next));
    if (!hits.length) return;
    typed = next;
    if (hits.length === 1 && hits[0].label === typed) return act(hits[0], e.shiftKey);
    draw();
  }
  addEventListener("keydown", onKey, true);
  addEventListener("scroll", close, true);
  addEventListener("blur", close, true);
})();
