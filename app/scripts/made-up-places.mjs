// The places that give models, played on this computer: the two of Ollama, OpenRouter and the other ready
// platforms, and any that is typed. Each has a port of its own, so that a trial sees who was asked and that
// a key came to one place and to no other. The window finds them by PROJECT_DESK_MODEL_PORTS.
//
//   const all = await places({ "ollama-cloud": KEY, "ollama-here": null });
//   open(data, { PROJECT_DESK_MODEL_PORTS: all.ports });
//   all.at("ollama-cloud").does = "refuses";     while the window runs
//
// A key is never kept: of each request only whether it was the right one, another, or none.
import { createServer } from "node:http";
import { readFileSync } from "node:fs";

const form = (name) => JSON.parse(readFileSync(new URL(`./made-up-places/${name}.json`, import.meta.url), "utf8"));
const copy = (what) => structuredClone(what);

/** What a place does in place of its answer. `redirects` needs `to`, the address. */
export const DOES = ["answers", "refuses", "busy", "breaks", "silent", "cut", "endless", "not-json", "redirects", "no-list"];

/** The paths of each kind of place: `list` (one or two), `left` (what is left of the money), `who` (whose key it is), `talk`. */
const PATHS = {
  "ollama-cloud": { "/api/tags": "list", "/v1/models": "list", "/api/balance": "left", "/v1/chat/completions": "talk", "/v1/messages": "talk" },
  "ollama-here": { "/api/version": "list", "/api/tags": "list", "/api/ps": "list", "/api/show": "one", "/v1/models": "list", "/v1/chat/completions": "talk" },
  openrouter: { "/api/v1/models": "list", "/api/v1/endpoints/zdr": "list", "/api/v1/key": "left", "/api/v1/chat/completions": "talk" },
  huggingface: { "/v1/models": "list", "/api/whoami-v2": "who", "/v1/chat/completions": "talk" },
  together: { "/v1/models": "list", "/v1/chat/completions": "talk" },
  fireworks: { "/inference/v1/models": "list", "/inference/v1/chat/completions": "talk" },
  deepinfra: { "/v1/openai/models": "list", "/v1/openai/chat/completions": "talk" },
};
/** Who gets the list: `open` all, also with a wrong key; `not-wrong` with no key or the right one; `key` the right one alone. */
const LIST_FOR = { "ollama-cloud": "open", "ollama-here": "open", openrouter: "open", huggingface: "open", deepinfra: "not-wrong", together: "key", fireworks: "key" };
/** A platform of which nothing more is known: the form of OpenAI, under whatever stands before it. */
const kindOf = (name, path) => (PATHS[name] ? PATHS[name][path] : path.endsWith("/chat/completions") ? "talk" : path.endsWith("/models") ? "list" : undefined);

/** One model of the cloud of Ollama, in both of its lists. */
export const inCloud = (name, { tools = true, context = 262144 } = {}) => ({ name, tools, context });
/** One in the local Ollama. `elsewhere`: a name that answers in the cloud. `loaded`: the length it was loaded with. */
export const inHere = (name, { tools = true, context = 131072, set = null, loaded = null, elsewhere = false, size = 4_700_000_000 } = {}) => ({ name, tools, context, set, loaded, elsewhere, size });
/** One of OpenRouter; the prices are its texts, in dollars for one token, and `null` for one that is missing. */
export const atRouter = (id, { prompt = "0.0000003", completion = "0.0000012", tools = true, context = 262144, more = {} } = {}) => ({ id, prompt, completion, tools, context, more });
/** One of Hugging Face, Together, Fireworks or DeepInfra; the prices are numbers, in dollars for a million, `null` for none. */
export const atPlatform = (id, { input = 0.3, output = 1.2, tools = true, context = 131072 } = {}) => ({ id, input, output, tools, context });
/** One of another platform, with what its list says beside the name. */
export const atOther = (id, more = {}) => ({ id, more });

const lists = {
  "ollama-cloud": (models, path) => {
    const real = form("ollama-cloud");
    if (path === "/api/tags")
      return { models: models.map((m) => ({ ...copy(real.tag), name: m.name, model: m.name, capabilities: ["completion", ...(m.tools ? ["tools"] : [])] })) };
    return {
      object: "list",
      data: models.map((m) => ({ ...real.data, id: m.name })),
      models: models.map((m) => ({ ...copy(real.model), slug: m.name, display_name: m.name, context_window: m.context, max_context_window: m.context })),
    };
  },
  // By the pages of Ollama, not from an answer of a real one.
  "ollama-here": (models, path) => {
    const details = { parent_model: "", format: "gguf", family: "llama", families: ["llama"], parameter_size: "8.0B", quantization_level: "Q4_0" };
    const one = (m) => ({
      name: m.name, model: m.name, modified_at: "2026-12-20T10:00:00+02:00", size: m.elsewhere ? 384 : m.size, digest: "0".repeat(64), details,
      ...(m.elsewhere ? { remote_model: m.name.replace(/[:-]cloud$/, ""), remote_host: "https://ollama.com:443" } : {}),
    });
    if (path === "/api/version") return { version: "0.0.0-made-up" };
    if (path === "/v1/models") return { object: "list", data: models.map((m) => ({ id: m.name, object: "model", created: 1, owned_by: "library" })) };
    if (path === "/api/ps") return { models: models.filter((m) => m.loaded).map((m) => ({ ...one(m), expires_at: "2027-01-01T12:00:00+02:00", size_vram: m.size, context_length: m.loaded })) };
    return { models: models.map(one) };
  },
  openrouter: (models, path) => {
    const real = form("openrouter");
    if (path.endsWith("/zdr")) return { data: models.map((m) => ({ ...copy(real.endpoint), name: `Made up | ${m.id}`, model_id: m.id, model_name: m.id, context_length: m.context, pricing: { prompt: m.prompt, completion: m.completion, discount: 0 } })) };
    const data = models.map((m) => ({
      ...copy(real.model), id: m.id, canonical_slug: m.id, name: m.id, context_length: m.context,
      pricing: { ...(m.prompt === null ? {} : { prompt: m.prompt }), ...(m.completion === null ? {} : { completion: m.completion }) },
      top_provider: { context_length: m.context, max_completion_tokens: 65536, is_moderated: false },
      supported_parameters: ["max_tokens", "temperature", ...(m.tools ? ["tools", "tool_choice"] : [])], ...m.more,
    }));
    return { data, total_count: data.length, links: real.links };
  },
};
const priced = (m, [input, output]) => (m.input === null ? {} : { pricing: { [input]: m.input, [output]: m.output } });
lists.huggingface = (models) => {
  const real = form("huggingface").model;
  return { object: "list", data: models.map((m) => ({ ...copy(real), id: m.id, providers: [{ ...copy(real.providers[0]), pricing: undefined, context_length: m.context, supports_tools: m.tools, ...priced(m, ["input", "output"]) }] })) };
};
lists.deepinfra = (models) => {
  const real = form("deepinfra").model;
  return { object: "list", data: models.map((m) => ({ ...copy(real), id: m.id, root: m.id, metadata: { ...copy(real.metadata), pricing: undefined, context_length: m.context, max_tokens: m.context, ...priced(m, ["input_tokens", "output_tokens"]) } })) };
};
// These two are not seen for real: Together by its library, and Fireworks from memory (answers/README.md of the task).
lists.together = (models) => models.map((m) => ({ id: m.id, object: "model", type: "chat", display_name: m.id, context_length: m.context, ...priced(m, ["input", "output"]) }));
lists.fireworks = (models) => ({ object: "list", data: models.map((m) => ({ id: m.id, object: "model", supports_chat: true, supports_tools: m.tools, context_length: m.context })) });
const plain = (models) => ({ object: "list", data: models.map((m) => ({ id: m.id, object: "model", created: 1, owned_by: "made-up", ...m.more })) });

/** A streamed answer in the form of OpenAI. `calls`: `[name, arguments]`; `fault`: an error in the middle, with status 200. */
function streamed({ text = "да", calls = [], sent = 12_000, answered = 900, cost, fault }) {
  const lines = [];
  const line = (what) => lines.push(`data: ${typeof what === "string" ? what : JSON.stringify(what)}\n\n`);
  if (text) line({ choices: [{ index: 0, delta: { role: "assistant", content: text } }] });
  if (fault) {
    line({ error: { code: 502, message: fault }, choices: [{ index: 0, delta: { content: "" }, finish_reason: "error" }] });
    return lines.join("");
  }
  if (calls.length) line({ choices: [{ index: 0, delta: { tool_calls: calls.map(([name, given], index) => ({ index, id: `call-${index + 1}`, type: "function", function: { name, arguments: JSON.stringify(given) } })) } }] });
  line({ choices: [{ index: 0, delta: {}, finish_reason: calls.length ? "tool_calls" : "stop" }] });
  line({ choices: [], usage: { prompt_tokens: sent, completion_tokens: answered, ...(cost === undefined ? {} : { cost }) } });
  line("[DONE]");
  return lines.join("");
}

/** What is left, by the page of `/api/balance`; not seen for real. */
export const leftInCloud = (left = 1.5, { all = 60, until = "2027-02-01T00:00:00Z", bought = 0 } = {}) => ({ included: { balance_usd: left, allowance_usd: all, period: { from: "2027-01-01T00:00:00Z", until } }, purchased: { balance_usd: bought } });
/** The older plan, in parts of a hundred. */
export const leftOfOlderPlan = (session, weekly) => ({ session: { remaining_percent: session, resets_at: "2027-01-01T18:00:00Z" }, weekly: { remaining_percent: weekly, resets_at: "2027-01-08T00:00:00Z" } });
/** The key of OpenRouter. Its label shows the two ends of a key, and must be seen nowhere. */
export const LABEL = "sk-or-v1-abc...xyz";
export const leftAtRouter = (limit = null, left = limit) => ({ data: { label: LABEL, limit, limit_remaining: left, usage: 2 } });

class Place {
  /** One of `DOES`, for everything; or for one kind of request: `{ list: "cut" }`. */
  does = "answers";
  /** Where a redirect leads. */
  to = null;
  models = [];
  /** What is left, in the form of the service: the body of `/api/balance` or of `/key`. `null`: it does not say. */
  left = null;
  /** Who gets the list: see `LIST_FOR`. */
  listFor;
  /** What it answers to a message, from what was asked: see `streamed`. */
  says = () => ({});
  /** `{ path, kind, key: "right" | "other" | "none", model?, most?, data_collection? }`, oldest first. */
  asked = [];
  #server;
  #held = new Set();

  constructor(name, key) {
    this.name = name;
    this.key = key;
    this.listFor = LIST_FOR[name] ?? "key";
    this.#server = createServer((request, answer) => {
      let body = "";
      request.setEncoding("utf8").on("data", (part) => (body += part)).on("end", () => this.#answer(request, answer, body));
    });
  }
  async open() {
    await new Promise((ready) => this.#server.listen(0, "127.0.0.1", ready));
    return this;
  }
  get port() {
    return this.#server.address().port;
  }
  /** How often a kind of request came, or all of them. */
  times = (kind) => this.asked.filter((one) => !kind || one.kind === kind).length;
  /** The local Ollama stops, or a platform is gone: nobody listens on its port any more. */
  async close() {
    for (const answer of this.#held) answer.destroy();
    this.#server.closeAllConnections();
    await new Promise((gone) => this.#server.close(gone));
  }

  #answer(request, answer, body) {
    const path = request.url.split("?")[0];
    const kind = kindOf(this.name, path);
    const given = request.headers.authorization ?? (request.headers["x-api-key"] && `Bearer ${request.headers["x-api-key"]}`);
    const key = !given ? "none" : this.key && given === `Bearer ${this.key}` ? "right" : "other";
    let what = {};
    try {
      what = body ? JSON.parse(body) : {};
    } catch {}
    this.asked.push({
      path: request.url, kind, key,
      ...(what.model && { model: what.model }), ...(what.max_tokens && { most: what.max_tokens }), ...(what.provider && { provider: what.provider }),
    });
    const does = typeof this.does === "string" ? this.does : (this.does[kind] ?? "answers");
    const json = (status, what, more = {}) => {
      const said = JSON.stringify(what);
      answer.writeHead(status, { "content-type": "application/json", "content-length": Buffer.byteLength(said), ...more }).end(said);
    };
    if (!kind || (kind === "list" && does === "no-list")) return json(404, { error: { message: "no such page" } });
    if (does === "silent") return void this.#held.add(answer);
    if (does === "refuses") return json(401, { error: { message: "the key is not known" } });
    if (does === "busy") return json(429, { error: { message: "too many requests" } }, { "retry-after": "60" });
    if (does === "breaks") return json(500, { error: { message: "something broke" } });
    if (does === "not-json") return void answer.writeHead(200, { "content-type": "text/html" }).end("<!doctype html><title>Sign in</title>");
    if (does === "redirects") return void answer.writeHead(307, { location: this.to }).end();
    // The balance and a conversation are for the right key alone.
    const lets = kind !== "list" || this.listFor === "key" ? key === "right" : this.listFor === "open" || key !== "other";
    if (this.key && !lets) return json(401, { error: { message: "the key is not known" } });

    if (kind === "talk") {
      const said = streamed(this.says(what, body) ?? {});
      answer.writeHead(200, { "content-type": "text/event-stream" });
      return void answer.end(does === "cut" ? said.slice(0, said.length / 2) : said);
    }
    if (kind === "left") return this.left ? json(200, this.left) : json(404, { error: { message: "no such page" } });
    if (kind === "who") return json(200, { type: "user", name: "made-up" });
    if (kind === "one") return this.#one(what.model ?? what.name, json);
    const list = JSON.stringify((lists[this.name] ?? plain)(this.models, path));
    answer.writeHead(200, { "content-type": "application/json" });
    if (does === "cut") return void answer.end(list.slice(0, list.length / 2));
    if (does === "endless") return this.#endless(answer, list);
    answer.end(list);
  }

  /** `/api/show` of the local Ollama. */
  #one(name, json) {
    const m = this.models.find((one) => one.name === name);
    if (!m) return json(404, { error: `model '${name}' not found` });
    json(200, {
      parameters: m.set ? `num_ctx                        ${m.set}` : "", template: "{{ .Prompt }}",
      details: { format: "gguf", family: "llama", parameter_size: "8.0B", quantization_level: "Q4_0" },
      model_info: { "general.architecture": "llama", "llama.context_length": m.context },
      capabilities: ["completion", ...(m.tools ? ["tools"] : [])],
      ...(m.elsewhere ? { remote_model: m.name, remote_host: "https://ollama.com:443" } : {}),
    });
  }

  /** A list that never ends, until the other side has had enough. `sent` says how much that was. */
  #endless(answer, list) {
    this.sent = 0;
    const part = " ".repeat(65536);
    answer.write(list.slice(0, -1));
    const more = () => {
      while (!answer.destroyed) {
        this.sent += part.length;
        if (!answer.write(part)) return void answer.once("drain", more);
      }
    };
    more();
  }
}

/** Opens a place for each name, with its key or `null`. */
export async function places(keys) {
  const all = new Map();
  for (const [name, key] of Object.entries(keys)) all.set(name, await new Place(name, key).open());
  const at = (name) => all.get(name) ?? assertThere(name, [...all.keys()]);
  return {
    at,
    /** For PROJECT_DESK_MODEL_PORTS. A place that is not in it has to be unreachable. */
    ports: [...all.values()].map((one) => `${one.name}=${one.port}`).join(","),
    /** Who got a key that is not its own, or a key where none is needed. Empty is good. */
    strays: () => [...all.values()].flatMap((one) => one.asked.filter((a) => a.key === "other" || (!one.key && a.key !== "none")).map((a) => `${one.name} ${a.path}`)),
    /** How many requests came in all. */
    times: () => [...all.values()].reduce((n, one) => n + one.times(), 0),
    close: () => Promise.all([...all.values()].map((one) => one.close())),
  };
}
function assertThere(name, names) {
  throw new Error(`no place „${name}“ is played here, only: ${names.join(", ")}`);
}
