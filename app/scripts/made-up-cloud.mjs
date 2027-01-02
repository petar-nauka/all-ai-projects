// The lists of Ollama in the cloud and what is left there, made up: for the trials of the window.
export const CLOUD = ["glm-5.3-flash", "kimi-k3", "gpt-oss:120b", "qwen3-coder:480b", "deepseek-v4", "minimax-m3", "a-new-one:7b"];
/** In its list, and without tools. */
const NO_TOOLS = "minimax-m3";
const LISTS = {
  "/api/tags": { models: CLOUD.map((name) => ({ name, model: name, modified_at: "2026-12-20T10:00:00Z", size: 384, digest: "0".repeat(64), details: {}, capabilities: ["completion", ...(name === NO_TOOLS ? [] : ["tools"])] })) },
  "/v1/models": { object: "list", data: CLOUD.map((id) => ({ id, object: "model", created: 1, owned_by: "ollama" })), models: CLOUD.map((slug) => ({ slug, display_name: slug, context_window: 262144, max_context_window: 262144 })) },
  "/api/balance": { included: { balance_usd: 12.5, allowance_usd: 20, period: {} }, purchased: { balance_usd: 0 } },
};

/** Answers a question for a list or for the money, and writes it in `told`. `false`: it is another question. */
export function tellsLists(request, answer, key, told) {
  const own = LISTS[request.url];
  if (!own) return false;
  const right = request.headers.authorization === `Bearer ${key}`;
  told.push({ url: request.url, key: right });
  if (request.url === "/api/balance" && !right) answer.writeHead(401).end("{}");
  else {
    const said = JSON.stringify(own);
    answer.writeHead(200, { "content-type": "application/json", "content-length": Buffer.byteLength(said) }).end(said);
  }
  return true;
}
