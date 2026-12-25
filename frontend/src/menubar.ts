import { MENUS, OS, accelerator, commands, inMenu, isEnabled, onChange, run, shortcutText, type Command, type MenuName } from "./commands";
import { openPop, watchPop } from "./popmenu";

type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
type Chrome = { os: string; own_titlebar: boolean; desktop_titlebar: boolean; setting: boolean };
type TauriWindow = { minimize(): Promise<void>; toggleMaximize(): Promise<void>; close(): Promise<void>; startResizeDragging(d: string): Promise<void>; isMaximized(): Promise<boolean>; onResized(fn: () => void): Promise<unknown> };
type TauriGlobal = { window?: { getCurrentWindow?: () => TauriWindow }; event?: { listen?: (name: string, fn: (e: { payload: unknown }) => void) => Promise<unknown> } };

const SVG = "http://www.w3.org/2000/svg";
const MENU_EVENT = "formskills:menu-command";
const EDGES = ["North", "South", "East", "West", "NorthEast", "NorthWest", "SouthEast", "SouthWest"];

const tauri = (): TauriGlobal | undefined => (window as unknown as { __TAURI__?: TauriGlobal }).__TAURI__;
export const currentWindow = (): TauriWindow | undefined => tauri()?.window?.getCurrentWindow?.();

function icon(path: string): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 12 12");
  svg.setAttribute("aria-hidden", "true");
  const p = document.createElementNS(SVG, "path");
  p.setAttribute("d", path);
  p.setAttribute("fill", "none");
  p.setAttribute("stroke", "currentColor");
  p.setAttribute("stroke-width", "1.2");
  p.setAttribute("stroke-linecap", "round");
  svg.append(p);
  return svg;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = cls;
  if (text) node.textContent = text;
  return node;
}

function signature(items: Command[]): string {
  return items.map((c) => `${c.group ?? ""}|${c.id}|${c.label}|${c.heading ? 1 : 0}`).join("\n");
}

function fillList(listBox: HTMLElement, items: Command[], close: () => void): void {
  const nodes: HTMLElement[] = [];
  let group: string | undefined = items[0]?.group;
  for (const c of items) {
    if (c.group !== group) {
      const sep = el("div", "ext-pop-sep");
      sep.setAttribute("role", "separator");
      nodes.push(sep);
      group = c.group;
    }
    if (c.heading) {
      nodes.push(el("p", "help-pop-label", c.label));
      continue;
    }
    const item = el("button", "ext-pop-item view-item");
    item.type = "button";
    item.setAttribute("role", "menuitem");
    item.dataset.command = c.id;
    item.append(el("span", "", c.label));
    const keys = shortcutText(c.shortcut);
    if (keys) item.append(el("span", "view-key", keys));
    item.addEventListener("click", () => {
      close();
      void run(c.id);
    });
    nodes.push(item);
  }
  listBox.replaceChildren(...nodes);
}

function syncEnabled(listBox: HTMLElement): void {
  for (const item of listBox.querySelectorAll<HTMLButtonElement>("[data-command]")) {
    const c = commands().find((x) => x.id === item.dataset.command);
    const off = !c || !isEnabled(c);
    if (item.disabled !== off) item.disabled = off;
  }
}

type Built = { root: HTMLElement; button: HTMLButtonElement; pop: HTMLElement; list: HTMLElement; key: string; names: MenuName[]; mnemonic: string };

const MNEMONICS: Record<MenuName, string> = { File: "f", Edit: "e", View: "v", Skills: "s", Agents: "a", Extensions: "x", Window: "w", Help: "h" };

function buildMenus(bar: HTMLElement, groups: { label: string; names: MenuName[]; mnemonic: string }[]): void {
  const built: Built[] = [];
  let open: Built | null = null;
  const close = (): void => {
    if (!open) return;
    open.pop.hidden = true;
    open.button.setAttribute("aria-expanded", "false");
    open = null;
  };
  const items = (b: Built): Command[] => b.names.flatMap((n) => inMenu(n).map((c) => (b.names.length > 1 ? { ...c, group: `${n}:${c.group ?? ""}` } : c)));
  const refresh = (b: Built): void => {
    const all = items(b);
    const key = signature(all);
    if (key !== b.key) {
      b.key = key;
      fillList(b.list, all, close);
    }
    if (b.root.hidden === (all.length > 0)) b.root.hidden = all.length === 0;
  };
  const show = (b: Built, focus: boolean): void => {
    if (open === b) return;
    close();
    refresh(b);
    syncEnabled(b.list);
    openPop(b.pop);
    b.button.setAttribute("aria-expanded", "true");
    open = b;
    if (focus) b.list.querySelector<HTMLButtonElement>("[data-command]:not(:disabled)")?.focus();
  };
  for (const g of groups) {
    const root = el("div", "menubar-menu");
    const button = el("button", "menubar-button");
    button.type = "button";
    const at = g.label.toLowerCase().indexOf(g.mnemonic);
    const text = el("span", "");
    text.append(g.label.slice(0, at), el("span", "menubar-key", g.label.charAt(at)), g.label.slice(at + 1));
    button.append(text);
    button.setAttribute("aria-haspopup", "menu");
    button.setAttribute("aria-expanded", "false");
    const pop = el("div", "ext-pop menubar-pop");
    pop.setAttribute("role", "menu");
    pop.setAttribute("aria-label", g.label);
    pop.hidden = true;
    const list = el("div", "ext-pop-list");
    list.setAttribute("role", "none");
    const more = el("div", "ext-pop-more");
    more.setAttribute("aria-hidden", "true");
    more.append(icon("M2 4 6 8l4-4"));
    pop.append(list, more);
    root.append(button, pop);
    bar.append(root);
    const b: Built = { root, button, pop, list, key: "", names: g.names, mnemonic: g.mnemonic };
    built.push(b);
    watchPop(pop);
    refresh(b);
    button.addEventListener("click", () => (open === b ? close() : show(b, false)));
    button.addEventListener("pointerenter", () => {
      if (open && open !== b) show(b, false);
    });
    root.addEventListener("keydown", (e) => {
      if (open !== b) return;
      const live = [...list.querySelectorAll<HTMLButtonElement>("[data-command]:not(:disabled)")];
      const at = live.indexOf(document.activeElement as HTMLButtonElement);
      const step = (d: number): void => {
        const bars = built.filter((x) => !x.root.hidden);
        const next = bars[(bars.indexOf(b) + d + bars.length) % bars.length];
        show(next, true);
        next.button.focus();
        next.list.querySelector<HTMLButtonElement>("[data-command]:not(:disabled)")?.focus();
      };
      const go = (to: number): void => {
        e.preventDefault();
        live[to]?.focus();
      };
      if (e.key === "Escape" || e.key === "Tab") {
        e.preventDefault();
        e.stopPropagation();
        close();
        button.focus();
      } else if (e.key === "Home") {
        go(0);
      } else if (e.key === "End") {
        go(live.length - 1);
      } else if (e.key.length === 1 && /\S/.test(e.key) && !e.ctrlKey && !e.metaKey && !e.altKey) {
        const order = live.map((_, i) => (at + 1 + i) % live.length);
        go(order.find((i) => (live[i].textContent ?? "").trim().toLowerCase().startsWith(e.key.toLowerCase())) ?? at);
      } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        go(e.key === "ArrowDown" ? (at + 1) % Math.max(1, live.length) : at > 0 ? at - 1 : live.length - 1);
      } else if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
        e.preventDefault();
        step(e.key === "ArrowRight" ? 1 : -1);
      }
    });
  }
  onChange(() => {
    for (const b of built) refresh(b);
    if (open) syncEnabled(open.list);
  });
  document.addEventListener("click", (e) => {
    if (open && !(e.target instanceof Element && e.target.closest(".menubar-menu"))) close();
  });
  const root = document.documentElement;
  let lone = false;
  let back: HTMLElement | null = null;
  const live = (): Built[] => built.filter((b) => !b.root.hidden && b.root.offsetParent !== null);
  const reach = (b: Built | undefined): void => {
    if (!b) return;
    const from = document.activeElement;
    if (from instanceof HTMLElement && from !== document.body && !from.closest(".menubar-menu")) back = from;
    show(b, true);
  };
  document.addEventListener("keydown", (e) => {
    if (e.key === "Alt") {
      lone = !e.repeat && !open && !e.ctrlKey && !e.metaKey && !e.shiftKey && !document.querySelector("dialog[open]");
      root.classList.toggle("is-menu-mnemonics", lone);
      return;
    }
    lone = false;
    if (open) {
      if (e.key === "Escape") close();
      return;
    }
    if (document.querySelector("dialog[open]") || e.ctrlKey || e.metaKey || e.shiftKey) return;
    const bars = live();
    const at = bars.findIndex((b) => b.button === document.activeElement);
    if (e.key === "F10" && !e.altKey) reach(bars[0]);
    else if (e.altKey && /^Key[A-Z]$/.test(e.code)) {
      const hit = bars.find((b) => b.mnemonic === e.code.slice(3).toLowerCase());
      if (!hit) return;
      reach(hit);
    } else if (at >= 0 && !e.altKey && (e.key === "ArrowRight" || e.key === "ArrowLeft")) bars[(at + (e.key === "ArrowRight" ? 1 : bars.length - 1)) % bars.length].button.focus();
    else if (at >= 0 && !e.altKey && ["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) reach(bars[at]);
    else if (at >= 0 && e.key === "Escape") {
      if (back?.isConnected) back.focus();
      else bars[at].button.blur();
    } else return;
    e.preventDefault();
  });
  document.addEventListener("keyup", (e) => {
    if (e.key !== "Alt") return;
    root.classList.remove("is-menu-mnemonics");
    if (!lone || open) return;
    lone = false;
    e.preventDefault();
    const from = document.activeElement;
    back = from instanceof HTMLElement && from !== document.body ? from : null;
    live()[0]?.button.focus();
  });
  document.addEventListener("pointerdown", () => {
    lone = false;
  }, true);
  window.addEventListener("blur", () => {
    lone = false;
    root.classList.remove("is-menu-mnemonics");
    close();
  });
}

function controls(win: TauriWindow): HTMLElement {
  const box = el("div", "titlebar-controls");
  const make = (label: string, path: string, act: () => Promise<void>, cls = ""): HTMLButtonElement => {
    const b = el("button", `titlebar-control ${cls}`.trim());
    b.type = "button";
    b.setAttribute("aria-label", label);
    b.title = label;
    b.append(icon(path));
    b.addEventListener("click", () => void act());
    return b;
  };
  const max = make("Maximise", "M2.5 2.5h7v7h-7z", () => win.toggleMaximize());
  const sync = (): void => {
    void win.isMaximized().then((on) => {
      const label = on ? "Restore" : "Maximise";
      if (max.title !== label) {
        max.title = label;
        max.setAttribute("aria-label", label);
        max.replaceChildren(icon(on ? "M3.5 4.5h5v5h-5zM5 3h4.5v4.5" : "M2.5 2.5h7v7h-7z"));
      }
    }).catch(() => undefined);
  };
  void win.onResized(sync);
  sync();
  box.append(make("Minimise", "M2.5 6h7", () => win.minimize()), max, make("Close", "M3 3l6 6M9 3l-6 6", () => win.close(), "titlebar-close"));
  return box;
}

function edges(win: TauriWindow): void {
  for (const edge of EDGES) {
    const handle = el("div", `resize-edge resize-${edge.toLowerCase()}`);
    handle.setAttribute("aria-hidden", "true");
    handle.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      void win.startResizeDragging(edge);
    });
    document.body.append(handle);
  }
}

function nativeMenu(invoke: Invoke): void {
  let queued = false;
  const push = (): void => {
    if (queued) return;
    queued = true;
    queueMicrotask(() => {
      queued = false;
      const items: Record<string, unknown>[] = [];
      for (const menu of MENUS) {
        let group: string | undefined;
        let first = true;
        for (const c of inMenu(menu)) {
          if (!first && c.group !== group) items.push({ menu, separator: true });
          first = false;
          group = c.group;
          items.push({ menu, id: c.id, label: c.label, accelerator: accelerator(c.shortcut), enabled: !c.heading && isEnabled(c), native: c.native ?? null });
        }
      }
      void invoke("menu_set", { menus: MENUS.filter((m) => inMenu(m).length > 0), items }).catch(() => undefined);
    });
  };
  onChange(push);
  push();
  void tauri()?.event?.listen?.(MENU_EVENT, (e) => void run(String(e.payload)));
}

export async function mountMenubar(invoke: Invoke | undefined, title: string): Promise<Chrome> {
  let chrome: Chrome = { os: OS, own_titlebar: false, desktop_titlebar: false, setting: false };
  if (invoke && (OS === "linux" || OS === "windows" || OS === "macos")) chrome = ((await invoke("window_chrome").catch(() => null)) as Chrome | null) ?? chrome;
  document.documentElement.dataset.os = OS;
  if (OS === "macos" && invoke) {
    nativeMenu(invoke);
    return chrome;
  }
  const bar = el("header", "titlebar");
  const nav = el("nav", "menubar");
  nav.setAttribute("aria-label", "Menu bar");
  const win = currentWindow();
  if (OS === "android") {
    bar.classList.add("appbar");
    const wide = window.matchMedia("(min-width: 1024px) and (pointer: fine)");
    const overflow = el("nav", "menubar appbar-overflow");
    overflow.setAttribute("aria-label", "Commands");
    buildMenus(overflow, [{ label: "Menu", names: [...MENUS], mnemonic: "m" }]);
    buildMenus(nav, MENUS.map((m) => ({ label: m, names: [m], mnemonic: MNEMONICS[m] })));
    const pick = (): void => {
      nav.hidden = !wide.matches;
      overflow.hidden = wide.matches;
    };
    wide.addEventListener("change", pick);
    pick();
    bar.append(el("span", "titlebar-title", title), nav, overflow);
  } else {
    buildMenus(nav, MENUS.map((m) => ({ label: m, names: [m], mnemonic: MNEMONICS[m] })));
    if (chrome.own_titlebar && win) {
      const mark = el("img", "titlebar-icon") as HTMLImageElement;
      mark.src = "/formskills.png";
      mark.alt = "";
      mark.width = 16;
      mark.height = 16;
      const name = el("span", "titlebar-title", title);
      name.setAttribute("data-tauri-drag-region", "");
      bar.setAttribute("data-tauri-drag-region", "");
      bar.append(mark, nav, name, controls(win));
      edges(win);
    } else {
      bar.classList.add("menubar-row");
      bar.append(nav);
    }
  }
  document.body.prepend(bar);
  return chrome;
}
