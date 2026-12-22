import { commands, isEnabled, register, run } from "./commands";

type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
type Provider = { id: string; kind: "preset" | "custom"; name: string; base_url: string; model: string; key_ref: string };
type Shown = { providers: { active: string; list: Provider[] }; assistant: { enabled: boolean }; keys: Record<string, boolean>; ends?: Record<string, string>; store?: "system" | "file" };
type Model = { id: string; endpoint: string };
type Call = { id: string; name: string; arguments: string };
type Message = { role: "user" | "assistant" | "tool"; content: string; tool_calls?: Call[]; tool_call_id?: string };
type Reply = { provider: string; model: string; endpoint: string; message: Message };
type Hooks = { invoke?: Invoke; say: (text: string) => void; open: () => void; close: () => void; settings: () => void };

const ROUNDS = 8;
const SYSTEM = "You are the assistant inside FormSkills, the Form family's viewer and installer of released agent skills. You act only by calling the tools you are given; each tool is one of FormSkills' own menu commands and takes no arguments. Say briefly what you did. Never claim a command ran unless its tool result says so.";

function find<T extends HTMLElement>(id: string): T {
  return document.getElementById(id) as T;
}

function setText(node: HTMLElement, text: string): void {
  if (node.textContent !== text) node.textContent = text;
}

export function mountAssistant(h: Hooks): { useOllama: () => void } {
  const pick = find<HTMLSelectElement>("provider-pick");
  if (!pick || !document.getElementById("assistant-log")) return { useOllama: () => h.settings() };
  const base = find<HTMLInputElement>("provider-url");
  const name = find<HTMLInputElement>("provider-name");
  const model = find<HTMLInputElement>("provider-model");
  const models = find<HTMLDataListElement>("provider-models");
  const listModels = find<HTMLButtonElement>("provider-list-models");
  const key = find<HTMLInputElement>("provider-key");
  const keySave = find<HTMLButtonElement>("provider-key-save");
  const keyClear = find<HTMLButtonElement>("provider-key-clear");
  const keyNote = find<HTMLElement>("provider-key-note");
  const add = find<HTMLButtonElement>("provider-add");
  const remove = find<HTMLButtonElement>("provider-remove");
  const enabled = find<HTMLInputElement>("assistant-enabled");
  const log = find<HTMLOListElement>("assistant-log");
  const form = find<HTMLFormElement>("assistant-form");
  const input = find<HTMLTextAreaElement>("assistant-input");
  const send = find<HTMLButtonElement>("assistant-send");
  const using = find<HTMLElement>("assistant-using");
  let state: Shown | null = null;
  let history: Message[] = [];
  let busy = false;

  const current = (): Provider | undefined => state?.providers.list.find((p) => p.id === pick.value);

  const where = (): string => (state?.store === "file" ? "an encrypted file only you can read, because this computer has no keychain FormSkills can reach" : "the system keychain");

  function fill(s: Shown): void {
    state = s;
    const row = document.getElementById("providers-row");
    if (row?.hidden) row.hidden = false;
    const ids = s.providers.list.map((p) => `${p.id}:${p.name}`).join("|");
    if (pick.dataset.key !== ids) {
      pick.dataset.key = ids;
      pick.replaceChildren(...s.providers.list.map((p) => {
        const o = document.createElement("option");
        o.value = p.id;
        o.textContent = p.kind === "custom" ? `${p.name} (yours)` : p.name;
        return o;
      }));
    }
    if (pick.value !== s.providers.active) pick.value = s.providers.active;
    if (enabled.checked !== s.assistant.enabled) enabled.checked = s.assistant.enabled;
    showProvider();
    const active = s.providers.list.find((p) => p.id === s.providers.active);
    setText(using, active ? `${active.name}${active.model ? `, ${active.model}` : ", no model chosen yet"}` : "");
    register([]);
  }

  function showProvider(): void {
    const p = current();
    if (!p) return;
    const custom = p.kind === "custom";
    if (base.value !== p.base_url) base.value = p.base_url;
    base.readOnly = !(custom || p.id === "ollama");
    if (name.value !== p.name) name.value = p.name;
    name.readOnly = !custom;
    if (document.activeElement !== model && model.value !== p.model) model.value = p.model;
    remove.hidden = !custom;
    const has = !!state?.keys[p.id];
    const end = state?.ends?.[p.id];
    setText(keyNote, has ? `A key is kept in ${where()}${end ? `, ends ${end}` : ""}.` :"No key kept. Local servers such as Ollama and LM Studio need none.");
    keyClear.disabled = !has;
  }

  async function save(next: Shown["providers"], assistant = state?.assistant ?? { enabled: false }): Promise<void> {
    if (!h.invoke) return;
    try {
      fill((await h.invoke("providers_set", { providersValue: next, assistant })) as Shown);
    } catch (e) {
      h.say(`Could not keep the provider setting: ${String(e)}`);
    }
  }

  function edited(change: (p: Provider) => void): void {
    if (!state) return;
    const list = state.providers.list.map((p) => ({ ...p }));
    const p = list.find((x) => x.id === pick.value);
    if (!p) return;
    change(p);
    void save({ active: pick.value, list });
  }

  pick.addEventListener("change", () => edited(() => undefined));
  base.addEventListener("change", () => edited((p) => (p.base_url = base.value.trim())));
  name.addEventListener("change", () => edited((p) => (p.name = name.value.trim() || p.name)));
  model.addEventListener("change", () => edited((p) => (p.model = model.value.trim())));
  enabled.addEventListener("change", () => {
    if (!state) return;
    void save(state.providers, { enabled: enabled.checked }).then(() => h.say(enabled.checked ? "The assistant is on: Window, Assistant opens it." : "The assistant is off."));
  });
  listModels.addEventListener("click", async () => {
    if (!h.invoke) return;
    listModels.disabled = true;
    try {
      const found = (await h.invoke("provider_models", { id: pick.value })) as Model[];
      models.replaceChildren(...found.map((m) => {
        const o = document.createElement("option");
        o.value = m.id;
        return o;
      }));
      h.say(`${current()?.name ?? "The provider"} lists ${found.length} models; type or pick one in Model.`);
    } catch (e) {
      h.say(String(e));
    } finally {
      listModels.disabled = false;
    }
  });
  keySave.addEventListener("click", async () => {
    if (!h.invoke || !key.value.trim()) return;
    try {
      fill((await h.invoke("provider_key_set", { id: pick.value, key: key.value })) as Shown);
      key.value = "";
      h.say(`The key is kept in ${where()}.`);
    } catch (e) {
      h.say(String(e));
    }
  });
  keyClear.addEventListener("click", async () => {
    if (!h.invoke) return;
    try {
      fill((await h.invoke("provider_key_set", { id: pick.value, key: "" })) as Shown);
      h.say("The key was removed.");
    } catch (e) {
      h.say(String(e));
    }
  });
  add.addEventListener("click", () => {
    if (!state) return;
    let n = 1;
    while (state.providers.list.some((p) => p.id === `custom-${n}`)) n += 1;
    const id = `custom-${n}`;
    const list = [...state.providers.list, { id, kind: "custom" as const, name: `My provider ${n}`, base_url: "https://example.com/v1", model: "", key_ref: `provider:${id}` }];
    void save({ active: id, list }).then(() => base.focus());
  });
  remove.addEventListener("click", () => {
    if (!state) return;
    const gone = pick.value;
    const list = state.providers.list.filter((p) => p.id !== gone);
    void save({ active: list[0]?.id ?? "opencode-zen", list });
  });

  function line(role: string, text: string): void {
    const li = document.createElement("li");
    li.className = `assistant-line assistant-${role}`;
    li.textContent = text;
    log.append(li);
    li.scrollIntoView({ block: "end" });
  }

  function tools(): { name: string; description: string }[] {
    return commands().filter((c) => c.assistant !== false && !c.heading && isEnabled(c)).map((c) => ({ name: c.id, description: `${c.menu}, ${c.label.replace(/\.\.\.$/, "")}${c.description ? `: ${c.description}` : ""}` }));
  }

  async function turn(text: string): Promise<void> {
    if (!h.invoke || !state) return;
    history.push({ role: "user", content: text });
    line("user", text);
    for (let round = 0; round < ROUNDS; round += 1) {
      const reply = (await h.invoke("assistant_send", { provider: state.providers.active, system: SYSTEM, messages: history, tools: tools() })) as Reply;
      history.push(reply.message);
      if (reply.message.content) line("assistant", reply.message.content);
      const calls = reply.message.tool_calls ?? [];
      if (!calls.length) return;
      for (const c of calls) {
        const label = commands().find((x) => x.id === c.name)?.label ?? c.name;
        let result: string;
        try {
          result = (await run(c.name)) ? `ran ${label}` : `${label} is not available now`;
        } catch (e) {
          result = `${label} failed: ${String(e)}`;
        }
        line("tool", result);
        history.push({ role: "tool", content: result, tool_call_id: c.id });
      }
    }
    line("tool", "Stopped after eight rounds of commands.");
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text || busy) return;
    busy = true;
    send.disabled = true;
    input.value = "";
    void turn(text).catch((err) => line("tool", String(err))).finally(() => {
      busy = false;
      send.disabled = false;
      input.focus();
    });
  });
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      form.requestSubmit();
    }
  });
  find<HTMLButtonElement>("assistant-clear").addEventListener("click", () => {
    history = [];
    log.replaceChildren();
  });
  find<HTMLButtonElement>("assistant-close").addEventListener("click", h.close);
  find<HTMLButtonElement>("assistant-settings").addEventListener("click", h.settings);

  register([{ id: "assistant-open", label: "Assistant", menu: "Window", group: "panels", assistant: false, enabled: () => !!state?.assistant.enabled && !!h.invoke, run: () => {
    h.open();
    input.focus();
  } }]);

  if (h.invoke) void (h.invoke("providers_get") as Promise<Shown>).then(fill).catch(() => undefined);

  return {
    useOllama: () => {
      if (!state) return;
      void save({ ...state.providers, active: "ollama" }).then(() => {
        if (state?.assistant.enabled) {
          h.open();
          input.focus();
        } else {
          h.settings();
          h.say("Ollama is the active provider. Turn the assistant on in Preferences to talk to it.");
        }
      });
    },
  };
}
