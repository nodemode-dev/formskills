import { DEFAULT_ACCENT, DEFAULT_THEME, THEMES, readChoice, setAccent, setTheme } from "./family-themes";
import { OS, register } from "./commands";
import type { Invoke } from "./engine-bridge";
import { UI_SCALE_EVENT, UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_PRESETS, clampScale, readScale, scaleChord, setScale, syncScale, zoomIn, zoomOut, zoomReset } from "./ui-scale";

type Hooks = { open: () => void; close: () => void; say: (text: string) => void; invoke?: Invoke };

function find<T extends HTMLElement>(id: string): T | null {
  return document.getElementById(id) as T | null;
}

function mountScale(say: (text: string) => void): void {
  const pick = find<HTMLSelectElement>("scale-pick");
  const custom = find<HTMLInputElement>("scale-custom");
  if (!pick || !custom) return;
  const show = (scale: number): void => {
    const preset = UI_SCALE_PRESETS.find((p) => Math.abs(p - scale) < 0.001);
    const value = preset === undefined ? "custom" : String(preset);
    if (pick.value !== value) pick.value = value;
    if (document.activeElement !== custom) custom.value = String(Math.round(scale * 100));
  };
  const apply = (scale: number): void => {
    void setScale(scale).then((now) => say(`Interface size: ${Math.round(now * 100)}%.`)).catch((e) => say(`Could not change the interface size: ${String(e)}`));
  };
  custom.min = String(UI_SCALE_MIN * 100);
  custom.max = String(UI_SCALE_MAX * 100);
  show(readScale());
  void syncScale().then(show).catch(() => undefined);
  document.addEventListener(UI_SCALE_EVENT, (e) => show((e as CustomEvent<{ scale: number }>).detail.scale));
  pick.addEventListener("change", () => {
    if (pick.value === "custom") {
      custom.focus();
      return;
    }
    apply(Number(pick.value));
  });
  custom.addEventListener("change", () => {
    const percent = Number(custom.value);
    if (!Number.isFinite(percent) || custom.value.trim() === "") {
      show(readScale());
      return;
    }
    const scale = clampScale(percent / 100);
    custom.value = String(Math.round(scale * 100));
    apply(scale);
  });
}

function mountView(hooks: Hooks): void {
  const step = (fn: () => Promise<number>) => (): void => void fn().catch((e) => hooks.say(`Could not change the interface size: ${String(e)}`));
  register([
    { id: "zoom-in", label: "Zoom In", menu: "View", group: "zoom", shortcut: { key: "=", page: true }, run: step(zoomIn) },
    { id: "zoom-out", label: "Zoom Out", menu: "View", group: "zoom", shortcut: { key: "-", page: true }, run: step(zoomOut) },
    { id: "zoom-reset", label: "Actual Size", menu: "View", group: "zoom", shortcut: { key: "0", page: true }, run: step(zoomReset) },
    { id: "settings-open", label: "Settings", menu: "View", group: "settings", shortcut: { key: "," }, run: hooks.open },
  ]);
}

function mountTitlebar(hooks: Hooks): void {
  const row = find<HTMLElement>("titlebar-row");
  const toggle = find<HTMLInputElement>("titlebar-switch");
  if (!row || !toggle || !hooks.invoke || OS !== "linux") return;
  const invoke = hooks.invoke;
  void (invoke("window_chrome") as Promise<{ desktop_titlebar: boolean }>).then((c) => {
    toggle.checked = c.desktop_titlebar;
    row.hidden = false;
  }).catch(() => undefined);
  toggle.addEventListener("change", () => {
    void invoke("window_titlebar_set", { on: toggle.checked })
      .then(() => hooks.say(toggle.checked ? "FormSkills will use the desktop's titlebar the next time it opens." : "FormSkills will draw its own titlebar the next time it opens."))
      .catch((e) => {
        toggle.checked = !toggle.checked;
        hooks.say(`Could not change the titlebar: ${String(e)}`);
      });
  });
}

function mountTheme(say: (text: string) => void): void {
  const themePick = find<HTMLSelectElement>("theme-pick");
  const accentPick = find<HTMLInputElement>("accent-pick");
  const accentReset = find<HTMLButtonElement>("accent-reset");
  if (!themePick || !accentPick || !accentReset) return;
  const choice = readChoice();
  themePick.append(...Object.entries(THEMES).map(([id, theme]) => {
    const option = document.createElement("option");
    option.value = id;
    option.textContent = theme.label;
    return option;
  }));
  themePick.value = THEMES[choice.theme] ? choice.theme : DEFAULT_THEME;
  accentPick.value = /^#[0-9a-f]{6}$/i.test(choice.accentColor) ? choice.accentColor : DEFAULT_ACCENT;
  const accentShown = (): void => {
    const same = accentPick.value.toLowerCase() === DEFAULT_ACCENT;
    if (accentReset.disabled !== same) accentReset.disabled = same;
  };
  accentShown();
  themePick.addEventListener("change", () => {
    setTheme(themePick.value);
    say(`Theme: ${THEMES[themePick.value]?.label ?? themePick.value}. It is kept for this computer.`);
  });
  accentPick.addEventListener("input", () => {
    setAccent(accentPick.value);
    accentShown();
  });
  accentReset.addEventListener("click", () => {
    accentPick.value = DEFAULT_ACCENT;
    setAccent(DEFAULT_ACCENT);
    accentShown();
    say("Accent back to formskills' own colour.");
  });
}

export function mountSettings(hooks: Hooks): void {
  window.addEventListener("keydown", (event) => {
    if (scaleChord(event)) event.preventDefault();
  });
  mountView(hooks);
  mountTitlebar(hooks);
  mountTheme(hooks.say);
  mountScale(hooks.say);
  find<HTMLButtonElement>("settings-close")?.addEventListener("click", hooks.close);
}
