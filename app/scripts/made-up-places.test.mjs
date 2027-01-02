// The made-up places of models: a stand-in that answers wrongly would make a trial pass for nothing.
import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { atOther, atPlatform, atRouter, inCloud, inHere, leftAtRouter, leftInCloud, places } from "./made-up-places.mjs";

const KEYS = { "ollama-cloud": "example-cloud-key", "ollama-here": null, openrouter: "example-router-key", "other-1": "example-other-key" };
let all;
const ask = (name, path, { key = KEYS[name], body, ...more } = {}) =>
  fetch(`http://127.0.0.1:${all.at(name).port}${path}`, { headers: key ? { authorization: `Bearer ${key}` } : {}, ...(body && { method: "POST", body: JSON.stringify(body) }), redirect: "manual", ...more });
const read = async (...given) => (await ask(...given)).json();

before(async () => (all = await places(KEYS)));
after(() => all.close());

test("every place has a port of its own, in the variable of the window", () => {
  const ports = all.ports.split(",").map((one) => one.split("="));
  assert.deepEqual(ports.map(([name]) => name), Object.keys(KEYS));
  assert.equal(new Set(ports.map(([, port]) => port)).size, 4);
  assert.throws(() => all.at("none"), /no place/);
});

test("the lists are open, with their models in the form of each place", async () => {
  all.at("ollama-cloud").models = [inCloud("one"), inCloud("two", { tools: false, context: 4096 })];
  const tags = await read("ollama-cloud", "/api/tags", { key: null });
  assert.deepEqual(tags.models.map((m) => [m.name, m.capabilities.includes("tools")]), [["one", true], ["two", false]]);
  const more = await read("ollama-cloud", "/v1/models", { key: null });
  assert.deepEqual(more.models.map((m) => [m.slug, m.context_window]), [["one", 262144], ["two", 4096]]);
  assert.deepEqual(more.data.map((m) => m.id), ["one", "two"]);

  all.at("openrouter").models = [atRouter("a/b"), atRouter("a/none", { prompt: null }), atRouter("a/router", { prompt: "-1" })];
  const list = (await read("openrouter", "/api/v1/models", { key: null })).data;
  assert.deepEqual(list.map((m) => m.pricing.prompt), ["0.0000003", undefined, "-1"]);

  all.at("other-1").models = [atOther("mine", { context_length: 32768 })];
  assert.deepEqual((await read("other-1", "/v1/models")).data.map((m) => [m.id, m.context_length]), [["mine", 32768]]);
});

test("the local Ollama: tools, length, a name that answers elsewhere, and what is loaded", async () => {
  all.at("ollama-here").models = [inHere("small", { tools: false }), inHere("good", { set: 65536, loaded: 65536 }), inHere("far-cloud", { elsewhere: true })];
  const tags = (await read("ollama-here", "/api/tags")).models;
  assert.deepEqual(tags.map((m) => "remote_host" in m), [false, false, true]);
  assert.deepEqual((await read("ollama-here", "/api/ps")).models.map((m) => [m.name, m.context_length]), [["good", 65536]]);
  const good = await read("ollama-here", "/api/show", { body: { model: "good" } });
  assert.deepEqual([good.capabilities, good.model_info["llama.context_length"], /65536/.test(good.parameters)], [["completion", "tools"], 131072, true]);
  assert.equal((await ask("ollama-here", "/api/show", { body: { model: "none" } })).status, 404);
});

test("without the right key there is no balance and no conversation; the key itself is not kept", async () => {
  const cloud = all.at("ollama-cloud");
  cloud.left = { made: "up" };
  cloud.asked.length = 0;
  assert.equal((await ask("ollama-cloud", "/api/balance", { key: null })).status, 401);
  assert.equal((await ask("ollama-cloud", "/v1/chat/completions", { key: "another", body: { model: "one" } })).status, 401);
  assert.deepEqual(await read("ollama-cloud", "/api/balance"), { made: "up" });
  assert.deepEqual(cloud.asked.map((a) => [a.kind, a.key]), [["left", "none"], ["talk", "other"], ["left", "right"]]);
  assert.ok(!JSON.stringify(cloud.asked).includes("example-cloud-key") && !JSON.stringify(cloud.asked).includes("another"));
  assert.deepEqual(all.strays(), ["ollama-cloud /v1/chat/completions"]);
  cloud.asked.length = 0;
});

test("a key at a place that needs none is told", async () => {
  await ask("ollama-here", "/api/tags", { key: "anything" });
  assert.deepEqual(all.strays(), ["ollama-here /api/tags"]);
  all.at("ollama-here").asked.length = 0;
});

test("a message: words, a call, the count, and an error in the middle", async () => {
  const router = all.at("openrouter");
  const say = async () => (await ask("openrouter", "/api/v1/chat/completions", { body: { model: "a/b", max_tokens: 900, provider: { data_collection: "deny" } } })).text();
  router.says = (asked) => ({ text: `от ${asked.model}`, calls: [["shell", { command: "dir" }]], cost: 0.01 });
  const said = await say();
  assert.ok(said.includes("от a/b") && said.includes('"finish_reason":"tool_calls"') && said.includes('"cost":0.01') && said.endsWith("data: [DONE]\n\n"));
  const { model, most, provider } = router.asked.at(-1);
  assert.deepEqual({ model, most, provider }, { model: "a/b", most: 900, provider: { data_collection: "deny" } });
  router.says = () => ({ fault: "the provider went away" });
  const broken = await say();
  assert.ok(broken.includes('"finish_reason":"error"') && !broken.includes("[DONE]"));
});

test("what goes wrong", async () => {
  const cloud = all.at("ollama-cloud");
  for (const [does, status] of [["refuses", 401], ["busy", 429], ["breaks", 500], ["no-list", 404]]) {
    cloud.does = does;
    assert.equal((await ask("ollama-cloud", "/api/tags")).status, status, does);
  }
  for (const does of ["cut", "not-json"]) {
    cloud.does = { list: does };
    await assert.rejects(read("ollama-cloud", "/api/tags"), does);
    assert.equal((await ask("ollama-cloud", "/api/balance")).status, 200, "the other requests go on");
  }
  cloud.does = "redirects";
  cloud.to = `http://127.0.0.1:${all.at("other-1").port}/v1/models`;
  const led = await ask("ollama-cloud", "/api/tags");
  assert.deepEqual([led.status, led.headers.get("location")], [307, cloud.to]);
  cloud.does = "silent";
  await assert.rejects(ask("ollama-cloud", "/api/tags", { signal: AbortSignal.timeout(200) }));
  cloud.does = { list: "endless" };
  const reader = (await ask("ollama-cloud", "/api/tags")).body.getReader();
  for (let got = 0; got < 1_000_000; ) got += (await reader.read()).value.length;
  await reader.cancel();
  await new Promise((r) => setTimeout(r, 100));
  const sent = cloud.sent;
  await new Promise((r) => setTimeout(r, 100));
  assert.equal(cloud.sent, sent, "it stops when the other side goes");
  cloud.does = "answers";
});

test("a place that stops is not there any more", async () => {
  const gone = await places({ "ollama-here": null });
  const { port } = gone.at("ollama-here");
  await gone.close();
  await assert.rejects(fetch(`http://127.0.0.1:${port}/api/tags`));
});

test("the ready platforms: who sees the list, with which key, and the price in each form", async () => {
  const own = Object.fromEntries(["huggingface", "together", "fireworks", "deepinfra"].map((name) => [name, `example-${name}-key`]));
  const ready = await places(own);
  const paths = { huggingface: "/v1/models", together: "/v1/models", fireworks: "/inference/v1/models", deepinfra: "/v1/openai/models" };
  const get = (name, path, key) => fetch(`http://127.0.0.1:${ready.at(name).port}${path}`, { headers: key ? { authorization: `Bearer ${key}` } : {} });
  const seen = {};
  for (const [name, path] of Object.entries(paths)) {
    ready.at(name).models = [atPlatform("a/b"), atPlatform("a/no-price", { input: null, tools: false })];
    seen[name] = [];
    for (const key of [null, "wrong", own[name]]) seen[name].push((await get(name, path, key)).status);
  }
  assert.deepEqual(seen, { huggingface: [200, 200, 200], together: [401, 401, 200], fireworks: [401, 401, 200], deepinfra: [200, 401, 200] });
  const list = async (name) => (await get(name, paths[name], own[name])).json();
  assert.deepEqual((await list("huggingface")).data.map((m) => [m.providers[0].pricing?.input, m.providers[0].supports_tools]), [[0.3, true], [undefined, false]]);
  assert.deepEqual((await list("deepinfra")).data.map((m) => m.metadata.pricing?.input_tokens), [0.3, undefined]);
  assert.deepEqual((await list("together")).map((m) => m.pricing?.output), [1.2, undefined]);
  assert.deepEqual((await list("fireworks")).data.map((m) => m.supports_tools), [true, false]);
  for (const [key, status] of [[null, 401], ["wrong", 401], [own.huggingface, 200]]) assert.equal((await get("huggingface", "/api/whoami-v2", key)).status, status);
  await ready.close();
});

test("a typed platform: its list behind the key, or open to all", async () => {
  const other = all.at("other-1");
  assert.equal((await ask("other-1", "/v1/models", { key: null })).status, 401);
  other.listFor = "open";
  assert.equal((await ask("other-1", "/v1/models", { key: null })).status, 200);
  other.listFor = "key";
});

test("what is left, as the pages of the services say it", async () => {
  all.at("ollama-cloud").left = leftInCloud(12.5);
  all.at("openrouter").left = leftAtRouter(10, 4);
  assert.equal((await read("ollama-cloud", "/api/balance")).included.balance_usd, 12.5);
  assert.equal((await read("openrouter", "/api/v1/key")).data.limit_remaining, 4);
});
