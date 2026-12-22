const SVG = "http://www.w3.org/2000/svg";
const RAIL_KEY = "formskills.prefsRailCollapsed";
const SPOT_KEY = "formskills.prefsSpot";
const SPY_MUTE = 700;
const GEAR = "M19.14 12.94c.04-.31.06-.63.06-.94 0-.31-.02-.63-.06-.94l2.03-1.58c.18-.14.23-.41.12-.61l-1.92-3.32c-.12-.22-.37-.29-.59-.22l-2.39.96c-.5-.38-1.03-.7-1.62-.94l-.36-2.54c-.04-.24-.24-.41-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.57-1.62.94l-2.39-.96c-.22-.08-.47 0-.59.22L2.74 8.87c-.12.21-.08.47.12.61l2.03 1.58c-.04.31-.06.63-.06.94s.02.63.06.94l-2.03 1.58c-.18.14-.23.41-.12.61l1.92 3.32c.12.22.37.29.59.22l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96c.22.08.47 0 .59-.22l1.92-3.32c.12-.22.07-.47-.12-.61l-2.01-1.58zM12 15.6c-1.98 0-3.6-1.62-3.6-3.6s1.62-3.6 3.6-3.6 3.6 1.62 3.6 3.6-1.62 3.6-3.6 3.6z";
const SECTIONS = [
  { id: "appearance", title: "Appearance", holds: ["theme-pick", "scale-pick"], icon: "M12 3.5a8.5 8.5 0 1 0 0 17c1.4 0 1.9-1 1.4-2-.6-1.300.2-2.500 1.600-2.500h2a3.500 3.500 0 0 0 3.500-3.500C20.500 7.400 16.700 3.500 12 3.500zM7.500 12h.01M9.500 8h.01M14.500 8h.01" },
  { id: "window", title: "Window", holds: ["menu-switch", "titlebar-switch"], icon: "M4 5.500h16v13H4zM4 9.500h16M6.500 7.500h.01M8.500 7.500h.01" },
  { id: "providers", title: "Assistant", holds: ["provider-pick"], icon: "M12 3.500v3M5.500 6.500h13v10h-13zM9 11h.01M15 11h.01M9 20h6M12 16.500v3.500" },
];

export type PrefsWindow = { open(section?: string): void; toggle(): void; say(text: string): void };

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = cls;
  if (text) node.textContent = text;
  return node;
}

function glyph(path: string, solid = false): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  const p = document.createElementNS(SVG, "path");
  p.setAttribute("d", path);
  p.setAttribute("fill", solid ? "currentColor" : "none");
  if (!solid) {
    p.setAttribute("stroke", "currentColor");
    p.setAttribute("stroke-width", "1.6");
    p.setAttribute("stroke-linecap", "round");
    p.setAttribute("stroke-linejoin", "round");
  }
  svg.append(p);
  return svg;
}

function button(cls: string, label: string, ...inside: Node[]): HTMLButtonElement {
  const b = el("button", cls);
  b.type = "button";
  if (label) {
    b.title = label;
    b.setAttribute("aria-label", label);
  }
  b.append(...inside);
  return b;
}

type Part = { tab: HTMLButtonElement; card: HTMLElement; head: HTMLButtonElement; body: HTMLElement; rows: HTMLElement[] };

export function mountPrefsWindow(): PrefsWindow | null {
  const old = document.getElementById("settings");
  if (!old) return null;
  const dialog = el("dialog", "prefs");
  dialog.setAttribute("aria-labelledby", "prefs-title");
  const head = el("header", "prefs-head");
  const title = el("h2", "prefs-title", "Preferences");
  title.id = "prefs-title";
  const x = button("prefs-x", "Close Preferences", glyph("M6 6l12 12M18 6L6 18"));
  const headIcon = el("span", "prefs-headicon");
  headIcon.append(glyph(GEAR, true));
  head.append(headIcon, title, x);
  const pages = el("div", "prefs-pages");
  const foot = el("footer", "prefs-foot");
  const done = button("btn btn-accent", "", document.createTextNode("Done"));
  const said = el("p", "prefs-said");
  said.setAttribute("role", "status");
  foot.append(said, done);
  const nav = el("nav", "prefs-nav");
  nav.setAttribute("role", "tablist");
  nav.setAttribute("aria-orientation", "vertical");
  nav.setAttribute("aria-label", "Preferences sections");
  const foldRail = button("prefs-fold", "Collapse tabs", glyph("M11 6l-6 6 6 6M19 6l-6 6 6 6"));
  const rail = el("div", "prefs-rail");
  rail.append(nav, foldRail);
  const wire = document.createElementNS(SVG, "svg");
  wire.setAttribute("class", "prefs-wire");
  wire.setAttribute("aria-hidden", "true");
  const shade = document.createElementNS(SVG, "path");
  shade.setAttribute("class", "prefs-wire-shade");
  const line = document.createElementNS(SVG, "path");
  line.setAttribute("class", "prefs-wire-line");
  wire.append(shade, line);
  const port = el("span", "prefs-port");
  port.setAttribute("aria-hidden", "true");

  const parts = new Map<string, Part>();
  for (const s of SECTIONS) {
    const rows = s.holds.map((id) => old.querySelector<HTMLElement>(`#${id}`)?.closest<HTMLElement>("fieldset")).filter((n): n is HTMLElement => !!n);
    if (!rows.length) continue;
    const tabIcon = el("span", "prefs-tabicon");
    tabIcon.append(glyph(s.icon));
    const tab = button("prefs-tab", "", tabIcon, el("span", "prefs-tablabel", s.title));
    tab.id = `prefs-tab-${s.id}`;
    tab.title = s.title;
    tab.tabIndex = -1;
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-selected", "false");
    tab.setAttribute("aria-controls", `prefs-${s.id}`);
    const secIcon = el("span", "prefs-secicon");
    secIcon.append(glyph(s.icon));
    const chevron = el("span", "prefs-chev");
    chevron.append(glyph("M7 10l5 5 5-5"));
    const secHead = button("prefs-sechead", "", secIcon, el("span", "", s.title), chevron);
    secHead.setAttribute("aria-expanded", "true");
    const body = el("div", "prefs-secbody");
    body.append(...rows);
    const card = el("section", "prefs-sec");
    card.id = `prefs-${s.id}`;
    card.setAttribute("role", "tabpanel");
    card.setAttribute("aria-labelledby", tab.id);
    card.append(secHead, body);
    nav.append(tab);
    pages.append(card);
    parts.set(s.id, { tab, card, head: secHead, body, rows });
    tab.addEventListener("click", () => show(s.id, "smooth"));
    secHead.addEventListener("click", () => fold(s.id));
  }
  dialog.append(head, pages, foot, rail, wire, port);
  old.remove();
  document.body.append(dialog);

  let current = "";
  let wireFrame = 0;
  let wireD = "";
  let portY = NaN;
  let spyFrame = 0;
  let spyMuted = 0;
  let offset = { x: 0, y: 0 };
  let kept = { x: 0, y: 0 };

  function draw(): void {
    const tab = parts.get(current)?.tab;
    const F = dialog.getBoundingClientRect();
    if (!dialog.open || !tab || !F.width) return;
    const N = nav.getBoundingClientRect();
    let T = tab.getBoundingClientRect();
    if (T.top < N.top || T.bottom > N.bottom) {
      nav.scrollTop += T.top < N.top ? T.top - N.top - 6 : T.bottom - N.bottom + 6;
      T = tab.getBoundingClientRect();
    }
    const toY = Math.round(head.getBoundingClientRect().bottom - F.top);
    const fromX = Math.round(T.right - F.left);
    const fromY = Math.round(T.top - F.top + T.height / 2);
    const edge = rail.getBoundingClientRect().right - F.left;
    const trunk = Math.round(edge - edge * 0.45);
    const dy = toY - fromY;
    const r = 10;
    const dir = dy > 0 ? 1 : -1;
    const d = Math.abs(dy) < 2 * r
      ? `M ${fromX} ${fromY} H ${trunk} V ${toY} H -7`
      : `M ${fromX} ${fromY} H ${trunk - r} a ${r} ${r} 0 0 ${dir > 0 ? 1 : 0} ${r} ${dir * r} V ${toY - dir * r} a ${r} ${r} 0 0 ${dir > 0 ? 0 : 1} ${r} ${dir * r} H -7`;
    if (d !== wireD) {
      wireD = d;
      shade.setAttribute("d", d);
      line.setAttribute("d", d);
    }
    if (toY !== portY) {
      portY = toY;
      port.style.transform = `translateY(${toY}px)`;
    }
  }

  function redraw(): void {
    if (wireFrame) return;
    wireFrame = requestAnimationFrame(() => {
      wireFrame = 0;
      draw();
    });
  }

  function mark(id: string): void {
    if (current === id) return;
    current = id;
    for (const [key, p] of parts) {
      const on = key === id;
      p.card.classList.toggle("is-current", on);
      p.tab.classList.toggle("is-active", on);
      p.tab.setAttribute("aria-selected", String(on));
      p.tab.tabIndex = on ? 0 : -1;
    }
    redraw();
  }

  function fold(id: string): void {
    const p = parts.get(id);
    if (!p) return;
    p.body.hidden = !p.body.hidden;
    p.card.classList.toggle("is-folded", p.body.hidden);
    p.head.setAttribute("aria-expanded", String(!p.body.hidden));
    redraw();
    spy();
  }

  function show(id: string, behavior: ScrollBehavior = "auto"): void {
    const p = parts.get(id);
    if (!p || p.card.hidden) return;
    mark(id);
    if (p.body.hidden) fold(id);
    if (!dialog.open) return;
    spyMuted = performance.now() + SPY_MUTE;
    const top = p.card.getBoundingClientRect().top - pages.getBoundingClientRect().top + pages.scrollTop - 12;
    pages.scrollTo({ top, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : behavior });
  }

  const shown = (): [string, Part][] => [...parts].filter(([, p]) => !p.card.hidden);

  function spy(): void {
    if (spyFrame) return;
    spyFrame = requestAnimationFrame(() => {
      spyFrame = 0;
      const all = shown();
      if (!pages.clientHeight || !all.length || performance.now() < spyMuted || pages.scrollHeight <= pages.clientHeight + 4) return;
      const edge = pages.getBoundingClientRect().top + 24;
      let best = all[0][0];
      if (pages.scrollTop + pages.clientHeight >= pages.scrollHeight - 2) best = all[all.length - 1][0];
      else for (const [key, p] of all) if (p.card.getBoundingClientRect().top <= edge) best = key;
      mark(best);
    });
  }

  function sift(): void {
    for (const [id, p] of parts) {
      const none = p.rows.every((r) => r.hidden);
      if (p.card.hidden === none) continue;
      p.card.hidden = none;
      p.tab.hidden = none;
      if (none && current === id) mark(shown()[0]?.[0] ?? "");
    }
    redraw();
  }

  function move(x: number, y: number): void {
    const box = dialog.getBoundingClientRect();
    if (!box.width) return;
    const left = box.left - offset.x;
    const top = box.top - offset.y;
    offset = {
      x: Math.min(Math.max(x, 48 - box.width - left), window.innerWidth - 48 - left),
      y: Math.min(Math.max(y, -top), window.innerHeight - 44 - top),
    };
    dialog.style.translate = offset.x || offset.y ? `${offset.x}px ${offset.y}px` : "";
  }

  try {
    const was = JSON.parse(localStorage.getItem(SPOT_KEY) ?? "{}") as { x?: unknown; y?: unknown };
    if (typeof was.x === "number" && typeof was.y === "number") kept = { x: was.x, y: was.y };
  } catch {
    kept = { x: 0, y: 0 };
  }
  head.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || (e.target as Element).closest("button")) return;
    const at = { ...offset };
    const drag = (ev: PointerEvent): void => move(at.x + ev.clientX - e.clientX, at.y + ev.clientY - e.clientY);
    const drop = (): void => {
      head.removeEventListener("pointermove", drag);
      head.removeEventListener("pointerup", drop);
      head.removeEventListener("pointercancel", drop);
      kept = { ...offset };
      try {
        localStorage.setItem(SPOT_KEY, JSON.stringify(kept));
      } catch {
        return;
      }
    };
    head.setPointerCapture(e.pointerId);
    head.addEventListener("pointermove", drag);
    head.addEventListener("pointerup", drop);
    head.addEventListener("pointercancel", drop);
  });

  let small = false;
  const paintRail = (): void => {
    dialog.classList.toggle("is-rail-collapsed", small);
    const say = small ? "Expand tabs" : "Collapse tabs";
    foldRail.title = say;
    foldRail.setAttribute("aria-label", say);
    foldRail.setAttribute("aria-expanded", String(!small));
  };
  try {
    small = localStorage.getItem(RAIL_KEY) === "1";
  } catch {
    small = false;
  }
  paintRail();
  foldRail.addEventListener("click", () => {
    small = !small;
    paintRail();
    redraw();
    try {
      localStorage.setItem(RAIL_KEY, small ? "1" : "0");
    } catch {
      return;
    }
  });

  const openers = (): void => {
    for (const b of document.querySelectorAll("[data-prefs-open]")) b.setAttribute("aria-expanded", String(dialog.open));
  };
  const close = (): void => {
    if (dialog.open) dialog.close();
  };
  nav.addEventListener("keydown", (e) => {
    const all = shown();
    const at = all.findIndex(([, p]) => p.tab === document.activeElement);
    const to = e.key === "ArrowDown" ? at + 1 : e.key === "ArrowUp" ? at - 1 + all.length : e.key === "Home" ? 0 : e.key === "End" ? all.length - 1 : -1;
    if (at < 0 || to < 0 || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    const [id, p] = all[to % all.length];
    show(id, "smooth");
    p.tab.focus({ preventScroll: true });
  });
  dialog.addEventListener("click", (e) => {
    if (e.target === dialog) close();
  });
  dialog.addEventListener("close", openers);
  x.addEventListener("click", close);
  done.addEventListener("click", close);
  pages.addEventListener("scroll", spy, { passive: true });
  new ResizeObserver(redraw).observe(dialog);
  window.addEventListener("resize", () => {
    move(offset.x, offset.y);
    redraw();
  });
  new MutationObserver(sift).observe(pages, { subtree: true, attributes: true, attributeFilter: ["hidden"] });
  mark(SECTIONS[0].id);
  sift();

  const open = (section?: string): void => {
    if (!dialog.open) {
      said.textContent = "";
      dialog.showModal();
      move(kept.x, kept.y);
    }
    if (section) show(section);
    openers();
    parts.get(current)?.tab.focus({ preventScroll: true });
    redraw();
  };
  return {
    open,
    toggle: () => (dialog.open ? close() : open()),
    say: (text) => {
      const now = dialog.open ? text : "";
      if (said.textContent !== now) said.textContent = now;
    },
  };
}
