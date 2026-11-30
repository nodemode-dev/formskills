import type { Invoke } from "./engine-bridge";

const FALLBACK = "THIRD-PARTY-NOTICES.txt beside the app holds the same text.";

export function initNotices(invoke: Invoke | undefined): void {
  const section = document.getElementById("about-notices") as HTMLDetailsElement | null;
  const text = document.getElementById("about-notices-text") as HTMLElement | null;
  if (!section || !text) return;
  let asked = false;
  section.addEventListener("toggle", () => {
    if (!section.open || asked) return;
    if (!invoke) {
      text.textContent = `Open the formskills app to read the notices here. ${FALLBACK}`;
      return;
    }
    asked = true;
    invoke("notices")
      .then((body) => {
        text.textContent = String(body);
      })
      .catch((e: unknown) => {
        asked = false;
        text.textContent = `The notices could not be loaded (${String(e)}). ${FALLBACK}`;
      });
  });
}
