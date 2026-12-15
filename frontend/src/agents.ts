import { OS, register, replaceGroup, type Command } from "./commands";

type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
type Agent = { id: string; label: string; found: boolean; program: string | null; how: string; hint: string };
type Hooks = { invoke?: Invoke; say: (text: string) => void; folder: () => string; providers: () => void; ollama: () => void };

const DESKTOP_ONLY = new Set(["cursor", "antigravity"]);
const TERMUX = new Set(["claude-code", "codex", "opencode", "grok-build"]);

export function mountAgents(h: Hooks): void {
  const fixed: Command[] = [
    { id: "agents-providers", label: "Language Model Providers...", menu: "Agents", group: "providers", description: "open the provider setting", run: h.providers },
    { id: "agents-refresh", label: "Find Agents Again", menu: "Agents", group: "providers", assistant: false, run: () => void detect(true) },
  ];
  register(fixed);

  async function list(): Promise<Agent[]> {
    if (!h.invoke) return [];
    return (await h.invoke("agents_detect")) as Agent[];
  }

  async function start(a: Agent): Promise<void> {
    if (a.id === "ollama") {
      h.ollama();
      return;
    }
    try {
      if (h.invoke) h.say(String(await h.invoke("agent_start", { id: a.id, folderPath: h.folder() || null })));
    } catch (e) {
      h.say(String(e));
    }
  }

  async function detect(say: boolean): Promise<void> {
    let found: Agent[] = [];
    try {
      found = await list();
    } catch (e) {
      h.say(`Could not look for agents: ${String(e)}`);
    }
    if (OS === "android") found = found.filter((a) => !DESKTOP_ONLY.has(a.id) && (TERMUX.has(a.id) || a.id === "ollama"));
    const ready = found.filter((a) => a.found);
    const missing = OS === "android" ? [] : found.filter((a) => !a.found);
    const setup = OS === "android" && !ready.some((a) => TERMUX.has(a.id)) ? found.find((a) => TERMUX.has(a.id) && a.hint.includes("Termux")) : undefined;
    replaceGroup("agents-setup", setup ? [{ id: "agents-termux-setup", label: "Set Up Termux for Agents", menu: "Agents", assistant: false, run: () => h.say(setup.hint) }] : []);
    replaceGroup("agents-found", ready.map((a) => ({ id: `agent-${a.id}`, label: a.id === "ollama" ? "Ollama" : `Start ${a.label}`, menu: "Agents", assistant: false, run: () => start(a) })));
    replaceGroup("agents-missing", missing.length ? [
      { id: "agents-missing-head", label: "Not found", menu: "Agents", heading: true, assistant: false, run: () => undefined },
      ...missing.map((a): Command => ({ id: `agent-${a.id}`, label: `${a.label}: how to install`, menu: "Agents", assistant: false, run: () => h.say(a.hint) })),
    ] : []);
    if (say) h.say(ready.length ? `Found ${ready.map((a) => a.label).join(", ")}.` : "No coding agent was found.");
  }

  void detect(false);
}
