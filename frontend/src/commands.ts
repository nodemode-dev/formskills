export const MENUS = ["File", "Edit", "View", "Skills", "Agents", "Extensions", "Window", "Help"] as const;
export type MenuName = (typeof MENUS)[number];
export type Os = "macos" | "windows" | "linux" | "android" | "browser";

export type Shortcut = { key: string; shift?: boolean; alt?: boolean; page?: boolean };

export type Command = {
  id: string;
  label: string;
  menu: MenuName;
  group?: string;
  shortcut?: Shortcut;
  native?: "undo" | "cut" | "copy" | "paste" | "select-all" | "minimize" | "zoom" | "close" | "fullscreen";
  heading?: boolean;
  assistant?: boolean;
  description?: string;
  enabled?: () => boolean;
  run: () => void | Promise<void>;
};

type Platform = { os?: string; form?: string };

function detectOs(): Os {
  const injected = (window as unknown as { __FORM_PLATFORM__?: Platform }).__FORM_PLATFORM__;
  if (injected?.os === "android") return "android";
  const tauri = !!(window as unknown as { __TAURI__?: unknown }).__TAURI__;
  if (!tauri) return "browser";
  if (/Mac/.test(navigator.platform)) return "macos";
  if (/Win/.test(navigator.platform)) return "windows";
  return "linux";
}

export const OS: Os = detectOs();
export const MAC_KEYS = OS === "macos" || (OS === "browser" && /Mac|iPhone|iPad/.test(navigator.platform));

const list: Command[] = [];
const listeners = new Set<() => void>();
let notifyQueued = false;

function changed(): void {
  if (notifyQueued) return;
  notifyQueued = true;
  queueMicrotask(() => {
    notifyQueued = false;
    for (const fn of listeners) fn();
  });
}

export function register(cmds: Command[]): void {
  for (const c of cmds) {
    const at = list.findIndex((x) => x.id === c.id);
    if (at >= 0) list[at] = c;
    else list.push(c);
  }
  changed();
}

export function replaceGroup(group: string, cmds: Command[]): void {
  const keep = list.filter((c) => c.group !== group);
  const first = list.findIndex((c) => c.group === group);
  const at = first < 0 ? keep.length : list.slice(0, first).filter((c) => c.group !== group).length;
  keep.splice(at, 0, ...cmds.map((c) => ({ ...c, group })));
  list.splice(0, list.length, ...keep);
  changed();
}

export function onChange(fn: () => void): void {
  listeners.add(fn);
}

export function commands(): readonly Command[] {
  return list;
}

export function inMenu(menu: MenuName): Command[] {
  return list.filter((c) => c.menu === menu);
}

export function isEnabled(c: Command): boolean {
  if (c.heading) return false;
  try {
    return c.enabled ? c.enabled() : true;
  } catch {
    return false;
  }
}

export async function run(id: string): Promise<boolean> {
  const c = list.find((x) => x.id === id);
  if (!c || !isEnabled(c)) return false;
  await c.run();
  return true;
}

const KEY_NAMES: Record<string, string> = { "=": "+", ",": ",", Escape: "Esc", ArrowLeft: "Left", ArrowRight: "Right" };

export function shortcutText(s: Shortcut | undefined): string {
  if (!s) return "";
  const parts = [MAC_KEYS ? "Cmd" : "Ctrl"];
  if (s.shift) parts.push("Shift");
  if (s.alt) parts.push(MAC_KEYS ? "Option" : "Alt");
  parts.push(KEY_NAMES[s.key] ?? s.key.toUpperCase());
  return parts.join(" ");
}

export function accelerator(s: Shortcut | undefined): string | undefined {
  if (!s) return undefined;
  const parts = ["CmdOrCtrl"];
  if (s.shift) parts.push("Shift");
  if (s.alt) parts.push("Alt");
  parts.push(s.key === "=" ? "Plus" : s.key.length === 1 ? s.key.toUpperCase() : s.key);
  return parts.join("+");
}

function matches(s: Shortcut, e: KeyboardEvent): boolean {
  const mod = MAC_KEYS ? e.metaKey : e.ctrlKey;
  if (!mod || !!s.shift !== e.shiftKey || !!s.alt !== e.altKey) return false;
  return e.key.toLowerCase() === s.key.toLowerCase() || (s.key === "=" && e.key === "+");
}

export function watchShortcuts(): void {
  if (OS === "macos") return;
  window.addEventListener("keydown", (e) => {
    if (e.defaultPrevented) return;
    const c = list.find((x) => x.shortcut && !x.shortcut.page && matches(x.shortcut, e));
    if (!c || !isEnabled(c)) return;
    e.preventDefault();
    void run(c.id);
  });
}

export function clickable(id: string): boolean {
  const el = document.getElementById(id) as HTMLButtonElement | null;
  return !!el && !el.disabled && el.getClientRects().length > 0;
}

export function click(id: string): void {
  (document.getElementById(id) as HTMLButtonElement | null)?.click();
}
