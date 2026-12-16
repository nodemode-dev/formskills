declare const __ENGINE_BRIDGE__: boolean | undefined;

export type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

type AndroidBridge = { invoke: (cmd: string, args: string, call: string) => void };
type Waiting = { resolve: (v: unknown) => void; reject: (e: unknown) => void };

function androidInvoke(bridge: AndroidBridge): Invoke {
  const waiting = new Map<string, Waiting>();
  let next = 0;
  (window as unknown as { __formskillsAnswer?: (call: string, ok: boolean, body: string) => void }).__formskillsAnswer = (call, ok, body) => {
    const w = waiting.get(call);
    if (!w) return;
    waiting.delete(call);
    let value: unknown = body;
    try {
      value = JSON.parse(body);
    } catch {
      value = body;
    }
    if (ok) w.resolve(value);
    else w.reject(typeof value === "string" ? value : JSON.stringify(value));
  };
  return (cmd, args = {}) =>
    new Promise((resolve, reject) => {
      next += 1;
      const call = `c${next}`;
      waiting.set(call, { resolve, reject });
      bridge.invoke(cmd, JSON.stringify(args), call);
    });
}

export function engineInvoke(): Invoke | undefined {
  const android = (window as unknown as { FormSkillsAndroid?: AndroidBridge }).FormSkillsAndroid;
  if (android && typeof android.invoke === "function") return androidInvoke(android);
  if (typeof __ENGINE_BRIDGE__ === "undefined" || !__ENGINE_BRIDGE__) return undefined;
  return async (cmd, args = {}) => {
    const answer = await fetch(`/api/engine/${cmd}`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(args) });
    const body = (await answer.json()) as { result?: unknown; error?: string };
    if (!answer.ok) throw body.error ?? `${cmd} failed`;
    return body.result;
  };
}
