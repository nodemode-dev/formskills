const NAV_MIN = 180;
const NAV_MAX = 420;
const NAV_DEFAULT = 232;
const NAV_COLLAPSE = 120;
const WIDTH_KEY = "formskills.homeNav";
const HIDDEN_KEY = "formskills.homeNavHidden";
const RECENT_KEY = "formskills.recentSkills";
const RECENT_KEEP = 12;
const ROW_CARDS = 4;
const SVG = "http://www.w3.org/2000/svg";
const TOPIC_ICONS: Record<string, string> = {
  Media: "M4 5.5h16v13H4zM10 9l5 3-5 3z",
  Design: "M4.500 19.500l1-4L16 5l3 3L8.500 18.500zM13.500 7.500l3 3",
  Documents: "M6.500 3.500h7l4 4v13h-11zM13.500 3.500v4h4M9 12h6M9 15.500h6",
  Family: "M4.500 4.500h6v6h-6zM13.500 4.500h6v6h-6zM4.500 13.500h6v6h-6zM13.500 13.500h6v6h-6z",
};
const SKILL_ICON = "M6.500 3.500h7l4 4v13h-11zM13.500 3.500v4h4";
const INSTALLED_ICON = "M12 4v10M8 10.500l4 4 4-4M5 16.500v3h14v-3";

export type Page = "start" | "browse";
export type Opened = { app: string; folder: string; name: string; from: string; text: string };
export type InstalledCard = { folder: string; where: string; state: string; note: boolean };
type Hooks = { topics: string[]; act: (to: string) => void; openRecent: (skill: Opened) => void };

export type Home = {
  page(): Page;
  go(page: Page): void;
  mark(row: string): void;
  counts(next: Record<string, number>): void;
  opened(skill: Opened): void;
  forget(app: string, folder: string): void;
  installed(cards: InstalledCard[], problem?: string): void;
  busy(on: boolean): void;
  togglePanel(): void;
};

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = cls;
  if (text) node.textContent = text;
  return node;
}

function setText(node: Element | null, text: string): void {
  if (node && node.textContent !== text) node.textContent = text;
}

function glyph(path: string): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("class", "home-icon");
  svg.setAttribute("aria-hidden", "true");
  const p = document.createElementNS(SVG, "path");
  p.setAttribute("d", path);
  svg.append(p);
  return svg;
}

function readRecent(): Opened[] {
  try {
    const kept = JSON.parse(localStorage.getItem(RECENT_KEY) ?? "[]") as unknown;
    if (!Array.isArray(kept)) return [];
    return kept.filter((r): r is Opened => !!r && ["app", "folder", "name", "from", "text"].every((k) => typeof (r as Record<string, unknown>)[k] === "string"));
  } catch {
    return [];
  }
}

type Card = { key: string; icon: string; kicker: string; name: string; text: string; note?: boolean; run: () => void };

function patchCards(grid: HTMLElement, cards: Card[]): void {
  const old = new Map([...grid.querySelectorAll<HTMLButtonElement>("[data-key]")].map((n) => [n.dataset.key ?? "", n]));
  const wanted = new Set(cards.map((c) => c.key));
  for (const [key, node] of old) if (!wanted.has(key)) node.remove();
  cards.forEach((c, i) => {
    let node = old.get(c.key);
    if (!node) {
      node = el("button", "home-card");
      node.type = "button";
      node.dataset.key = c.key;
      const head = el("span", "home-card-kicker");
      head.append(glyph(c.icon), el("span", "home-card-from"));
      const name = el("span", "home-card-name");
      name.translate = false;
      node.append(head, name, el("span", "home-card-text"));
    }
    node.onclick = c.run;
    setText(node.querySelector(".home-card-from"), c.kicker);
    setText(node.querySelector(".home-card-name"), c.name);
    const text = node.querySelector(".home-card-text");
    setText(text, c.text);
    text?.classList.toggle("is-note", !!c.note);
    if (node.title !== c.text) node.title = c.text;
    if (grid.children[i] !== node) grid.insertBefore(node, grid.children[i] ?? null);
  });
}

/** The home page and the side panel beside every page. The demos' pages have neither, so there this answers null. */
export function mountHome(h: Hooks): Home | null {
  const root = document.getElementById("home");
  const start = document.getElementById("home-start");
  const browse = document.getElementById("home-browse");
  if (!root || !start || !browse) return null;
  const find = <T extends HTMLElement>(cls: string): T => root.querySelector(`.${cls}`) as T;
  const nav = find("home-nav");
  const greeting = find("home-title");
  const recentSection = find("home-recent");
  const recentGrid = recentSection.querySelector(".home-cards") as HTMLElement;
  const installedGrid = root.querySelector(".home-installed .home-cards") as HTMLElement;
  const installedNone = installedGrid.querySelector(".is-empty") as HTMLElement;
  const topics = find("home-topics");
  let page: Page = "start";
  let recent = readRecent();

  topics.append(...h.topics.map((t) => {
    const row = el("button", "home-row");
    row.type = "button";
    row.dataset.go = `topic:${t}`;
    row.title = `Skills of the apps for ${t.toLowerCase()}`;
    const count = el("span", "home-count");
    count.dataset.count = `topic:${t}`;
    row.append(glyph(TOPIC_ICONS[t] ?? TOPIC_ICONS.Family), el("span", "home-row-label", t), count);
    return row;
  }));
  find("home-demos").append(...[...browse.querySelectorAll(".demo-cards > li")].map((li) => li.cloneNode(true)));

  const greet = (): void => {
    const hour = new Date().getHours();
    setText(greeting, hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening");
  };

  const showRecent = (): void => {
    const none = !recent.length;
    if (recentSection.hidden !== none) recentSection.hidden = none;
    patchCards(recentGrid, recent.slice(0, ROW_CARDS).map((r) => ({ key: `${r.app}/${r.folder}`, icon: SKILL_ICON, kicker: r.from, name: r.name, text: r.text, run: () => h.openRecent(r) })));
  };
  const keepRecent = (): void => {
    showRecent();
    try {
      localStorage.setItem(RECENT_KEY, JSON.stringify(recent));
    } catch {
      return;
    }
  };

  const rows = (): HTMLButtonElement[] => [...nav.querySelectorAll<HTMLButtonElement>(".home-row")];
  const go = (next: Page): void => {
    if (page === next) return;
    const lost = (page === "start" ? start : browse).contains(document.activeElement);
    page = next;
    if (next === "start") greet();
    start.hidden = next !== "start";
    browse.hidden = next !== "browse";
    if (lost) {
      const row = rows().find((r) => r.dataset.go === next && r.getClientRects().length > 0);
      (row ?? find("home-main")).focus({ preventScroll: true });
    }
  };

  let width = NAV_DEFAULT;
  const seam = find("home-seam");
  const hideTab = find("home-hide");
  const showTab = find("home-show");
  const paint = (to: number): void => {
    width = Math.round(Math.max(NAV_MIN, Math.min(NAV_MAX, to)));
    const px = `${width}px`;
    if (root.style.getPropertyValue("--home-nav-w") === px) return;
    root.style.setProperty("--home-nav-w", px);
    seam.setAttribute("aria-valuenow", String(width));
  };
  const save = (): void => {
    try {
      localStorage.setItem(WIDTH_KEY, `${width}px`);
      localStorage.setItem(HIDDEN_KEY, root.classList.contains("is-nav-hidden") ? "1" : "0");
    } catch {
      return;
    }
  };
  const hide = (on: boolean): void => {
    const inside = nav.contains(document.activeElement) || document.activeElement === hideTab || document.activeElement === seam || document.activeElement === showTab;
    root.classList.toggle("is-nav-hidden", on);
    if (inside) (on ? showTab : hideTab).focus({ preventScroll: true });
    save();
  };
  try {
    const kept = parseFloat(localStorage.getItem(WIDTH_KEY) ?? "");
    if (Number.isFinite(kept)) paint(kept);
    root.classList.toggle("is-nav-hidden", localStorage.getItem(HIDDEN_KEY) === "1");
  } catch {
    width = NAV_DEFAULT;
  }
  hideTab.addEventListener("click", () => hide(true));
  showTab.addEventListener("click", () => hide(false));
  seam.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    seam.setPointerCapture(e.pointerId);
    seam.focus({ preventScroll: true });
    const from = e.clientX;
    const before = width;
    const wide = nav.getBoundingClientRect().width || width;
    let moved = false;
    seam.classList.add("is-dragging");
    const end = (): void => {
      seam.classList.remove("is-dragging");
      seam.removeEventListener("pointermove", move);
      seam.removeEventListener("pointerup", end);
      seam.removeEventListener("pointercancel", end);
      if (moved) save();
    };
    const move = (ev: PointerEvent): void => {
      const raw = wide + ev.clientX - from;
      if (!moved && Math.abs(ev.clientX - from) < 2) return;
      moved = true;
      if (raw < NAV_COLLAPSE) {
        paint(before);
        end();
        hide(true);
        return;
      }
      paint(raw);
    };
    seam.addEventListener("pointermove", move);
    seam.addEventListener("pointerup", end);
    seam.addEventListener("pointercancel", end);
  });
  seam.addEventListener("dblclick", () => {
    paint(NAV_DEFAULT);
    save();
  });
  seam.addEventListener("keydown", (e) => {
    const step = e.shiftKey ? 32 : 8;
    const to = e.key === "ArrowRight" ? width + step : e.key === "ArrowLeft" ? width - step : e.key === "Home" ? NAV_MIN : e.key === "End" ? NAV_MAX : e.key === "Enter" ? NAV_DEFAULT : NaN;
    if (Number.isNaN(to) || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    paint(to);
    save();
  });

  nav.addEventListener("wheel", (e) => {
    if (Math.abs(e.deltaY) <= Math.abs(e.deltaX) || nav.scrollWidth <= nav.clientWidth) return;
    e.preventDefault();
    nav.scrollLeft += e.deltaY;
  }, { passive: false });
  root.addEventListener("click", (e) => {
    const to = (e.target as Element).closest<HTMLElement>("[data-go]")?.dataset.go;
    if (to) h.act(to);
  });
  greet();
  showRecent();

  return {
    page: () => page,
    go,
    mark: (row) => {
      for (const r of rows()) {
        const on = r.dataset.go === row;
        if (r.classList.contains("is-active") === on) continue;
        r.classList.toggle("is-active", on);
        if (on) {
          r.setAttribute("aria-current", "page");
          r.scrollIntoView({ block: "nearest", inline: "nearest" });
        } else r.removeAttribute("aria-current");
      }
    },
    counts: (next) => {
      for (const node of nav.querySelectorAll<HTMLElement>("[data-count]")) {
        const n = next[node.dataset.count ?? ""];
        if (n !== undefined) setText(node, String(n));
      }
    },
    opened: (skill) => {
      recent = [skill, ...recent.filter((r) => r.app !== skill.app || r.folder !== skill.folder)].slice(0, RECENT_KEEP);
      keepRecent();
    },
    forget: (app, folder) => {
      const left = recent.filter((r) => r.app !== app || r.folder !== folder);
      if (left.length === recent.length) return;
      recent = left;
      keepRecent();
    },
    installed: (cards, problem = "") => {
      installedNone.classList.remove("is-skeleton");
      setText(installedNone.querySelector(".home-card-name"), problem ? "Could not read what is installed" : "Nothing installed yet");
      setText(installedNone.querySelector(".home-card-text"), problem || "Open a skill and press Install, or Install all on an app.");
      if (installedNone.hidden !== cards.length > 0) installedNone.hidden = cards.length > 0;
      patchCards(installedGrid, cards.slice(0, ROW_CARDS).map((c) => ({ key: c.folder, icon: INSTALLED_ICON, kicker: c.where, name: c.folder, text: c.state, note: c.note, run: () => h.act("installed") })));
    },
    busy: (on) => {
      const button = find<HTMLButtonElement>("home-refresh");
      if (button.disabled !== on) button.disabled = on;
    },
    togglePanel: () => hide(!root.classList.contains("is-nav-hidden")),
  };
}
