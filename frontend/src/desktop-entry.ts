import type { Invoke } from "./engine-bridge";

type EntryStatus = { outcome: "none" | "added" | "updated" | "kept" | "off" | "failed"; appimage: boolean; enabled: boolean; path: string };

function find<T extends HTMLElement>(id: string): T | null {
  return document.getElementById(id) as T | null;
}

export function mountDesktopEntry(invoke: Invoke | undefined, say: (text: string) => void): void {
  const row = find<HTMLElement>("menu-row");
  const toggle = find<HTMLInputElement>("menu-switch");
  const notice = find<HTMLElement>("menu-notice");
  const remove = find<HTMLButtonElement>("menu-notice-remove");
  const close = find<HTMLButtonElement>("menu-notice-close");
  if (!invoke || !row || !toggle || !notice || !remove || !close) return;

  const show = (s: EntryStatus): void => {
    if (row.hidden === s.appimage) row.hidden = !s.appimage;
    if (toggle.checked !== s.enabled) toggle.checked = s.enabled;
    toggle.disabled = false;
  };
  const set = async (on: boolean): Promise<boolean> => {
    toggle.disabled = true;
    try {
      const s = (await invoke("desktop_entry_set", { on })) as EntryStatus;
      show(s);
      say(on ? (s.outcome === "failed" ? "FormSkills could not be added to the applications menu." : "FormSkills is in your applications menu.") : "FormSkills was taken out of the applications menu; it stays out until you turn this on again in Preferences.");
      return true;
    } catch (e) {
      toggle.checked = !on;
      toggle.disabled = false;
      say(`Could not change the applications menu: ${String(e)}`);
      return false;
    }
  };

  toggle.addEventListener("change", () => void set(toggle.checked));
  close.addEventListener("click", () => {
    notice.hidden = true;
  });
  remove.addEventListener("click", async () => {
    remove.disabled = true;
    if (await set(false)) notice.hidden = true;
    remove.disabled = false;
  });

  void (invoke("desktop_entry_status") as Promise<EntryStatus>)
    .then((s) => {
      show(s);
      if (s.outcome === "added") notice.hidden = false;
    })
    .catch(() => undefined);
}
