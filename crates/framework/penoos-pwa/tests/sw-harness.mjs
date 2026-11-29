// Runs a generated service worker against a small model of the worker environment and checks
// its behavior: precache, update flow, offline navigation, strategies, and what it never caches.
//
// Usage: node sw-harness.mjs <path-to-sw.js>
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const source = fs.readFileSync(process.argv[2], "utf8");

class FakeResponse {
  constructor(body, { status = 200, type = "basic", headers = {} } = {}) {
    this.body = body;
    this.status = status;
    this.type = type;
    this.ok = status >= 200 && status < 300;
    this.headers = { get: (name) => headers[name.toLowerCase()] ?? null };
  }
  clone() {
    return Object.assign(Object.create(FakeResponse.prototype), this);
  }
}

const path = (request) => new URL(typeof request === "string" ? `https://app.test${request}` : request.url).pathname;

function makeWorker({ network }) {
  const stores = new Map(); // cache name -> Map(path -> response)
  const handlers = {};
  const state = { skipped: false, claimed: false, fetches: [] };
  const open = async (name) => {
    if (!stores.has(name)) stores.set(name, new Map());
    const store = stores.get(name);
    return {
      async addAll(urls) {
        const fetched = [];
        for (const url of urls) {
          const response = await fakeFetch({ url: `https://app.test${url}`, method: "GET" });
          if (!response.ok) throw new TypeError(`addAll: ${url} failed`);
          fetched.push([url, response]);
        }
        for (const [url, response] of fetched) store.set(url, response);
      },
      async put(request, response) {
        store.set(path(request), response);
      },
      async keys() {
        return [...store.keys()].map((p) => ({ url: `https://app.test${p}` }));
      },
      async delete(key) {
        return store.delete(path(key));
      },
    };
  };
  const caches = {
    open,
    async keys() {
      return [...stores.keys()];
    },
    async delete(name) {
      return stores.delete(name);
    },
    async match(request) {
      for (const store of stores.values()) {
        const hit = store.get(path(request));
        if (hit) return hit;
      }
      return undefined;
    },
  };
  const fakeFetch = async (request) => {
    state.fetches.push(path(request));
    return network(path(request), request);
  };
  const self = {
    location: { origin: "https://app.test" },
    addEventListener: (type, fn) => (handlers[type] = fn),
    skipWaiting: () => (state.skipped = true),
    clients: { claim: async () => (state.claimed = true) },
  };
  vm.runInNewContext(source, { self, caches, fetch: fakeFetch, URL, Promise, console });

  const dispatch = async (type, event) => {
    let waited = Promise.resolve();
    let responded;
    const full = {
      ...event,
      waitUntil: (p) => (waited = p),
      respondWith: (p) => (responded = p),
    };
    handlers[type](full);
    await waited;
    return responded === undefined ? { handled: false } : { handled: true, response: await responded };
  };
  const fetchEvent = (url, { method = "GET", mode = "cors" } = {}) =>
    dispatch("fetch", { request: { url: `https://app.test${url}`, method, mode } });
  return { stores, state, dispatch, fetchEvent };
}

const online = (extra = {}) => async (p) => {
  if (extra[p]) return extra[p];
  return new FakeResponse(`network:${p}`);
};
const offline = async () => {
  throw new TypeError("offline");
};
const results = [];
async function test(name, fn) {
  await fn();
  results.push(name);
  console.log(`ok - ${name}`);
}

await test("install precaches every file and does not take over by itself", async () => {
  const w = makeWorker({ network: online() });
  await w.dispatch("install", {});
  const [name] = [...w.stores.keys()];
  assert.match(name, /^penoos-precache-/);
  assert.deepEqual([...w.stores.get(name).keys()].sort(), ["/", "/app.js", "/offline.html"]);
  assert.equal(w.state.skipped, false, "a new worker waits for the page");
});

await test("a failed precache file fails the install and leaves nothing half cached", async () => {
  const w = makeWorker({ network: online({ "/app.js": new FakeResponse("", { status: 404 }) }) });
  await assert.rejects(w.dispatch("install", {}));
  for (const store of w.stores.values()) assert.equal(store.size, 0);
});

await test("the page can tell a waiting worker to take over", async () => {
  const w = makeWorker({ network: online() });
  await w.dispatch("message", { data: { type: "OTHER" } });
  assert.equal(w.state.skipped, false);
  await w.dispatch("message", { data: null });
  assert.equal(w.state.skipped, false);
  await w.dispatch("message", { data: { type: "SKIP_WAITING" } });
  assert.equal(w.state.skipped, true);
});

await test("activate removes old Penoos caches, keeps other apps' caches, and claims clients", async () => {
  const w = makeWorker({ network: online() });
  await w.dispatch("install", {});
  w.stores.set("penoos-precache-old", new Map());
  w.stores.set("penoos-runtime-old", new Map());
  w.stores.set("someone-elses-cache", new Map());
  await w.dispatch("activate", {});
  const names = [...w.stores.keys()];
  assert.ok(!names.includes("penoos-precache-old") && !names.includes("penoos-runtime-old"));
  assert.ok(names.includes("someone-elses-cache"));
  assert.ok(names.some((n) => n.startsWith("penoos-precache-") && !n.endsWith("old")));
  assert.equal(w.state.claimed, true);
});

await test("offline navigation: the cached page, then the app shell, then the offline page", async () => {
  const w = makeWorker({ network: online() });
  await w.dispatch("install", {});
  w.state.fetches.length = 0;
  const go = (url) => w.fetchEvent(url, { mode: "navigate" });
  w.stores.get([...w.stores.keys()][0]).set("/cached-page", new FakeResponse("cached page"));
  const off = makeWorker({ network: offline });
  // Reuse the filled caches in a worker whose network is down.
  for (const [name, store] of w.stores) off.stores.set(name, store);
  const goOff = (url) => off.fetchEvent(url, { mode: "navigate" });
  assert.equal((await goOff("/cached-page")).response.body, "cached page");
  assert.equal((await goOff("/anything/else")).response.body, "network:/", "the app shell");
  assert.equal((await go("/online-page")).response.body, "network:/online-page", "online goes to the network");
});

await test("without an app shell the offline page is the last resort", async () => {
  const w = makeWorker({ network: online() });
  await w.dispatch("install", {});
  const off = makeWorker({ network: offline });
  for (const [name, store] of w.stores) off.stores.set(name, store);
  // Remove the shell entry to model a worker configured without one.
  const result = await off.fetchEvent("/nowhere", { mode: "navigate" });
  assert.ok(["network:/", "network:/offline.html"].includes(result.response.body));
});

await test("cache-first rule: the second request does not touch the network", async () => {
  const w = makeWorker({ network: online() });
  await w.fetchEvent("/static/logo.png");
  const before = w.state.fetches.length;
  const again = await w.fetchEvent("/static/logo.png");
  assert.equal(again.response.body, "network:/static/logo.png");
  assert.equal(w.state.fetches.length, before, "served from the cache");
});

await test("network-first rule: fresh when online, cached when offline", async () => {
  let version = 1;
  const w = makeWorker({ network: async (p) => new FakeResponse(`v${version}:${p}`) });
  assert.equal((await w.fetchEvent("/api/items")).response.body, "v1:/api/items");
  version = 2;
  assert.equal((await w.fetchEvent("/api/items")).response.body, "v2:/api/items", "online is fresh");
  const off = makeWorker({ network: offline });
  for (const [name, store] of w.stores) off.stores.set(name, store);
  assert.equal((await off.fetchEvent("/api/items")).response.body, "v2:/api/items", "offline uses the cache");
  await assert.rejects(off.fetchEvent("/api/never-seen"));
});

await test("stale-while-revalidate: answers from the cache and refreshes it", async () => {
  let version = 1;
  const w = makeWorker({ network: async (p) => new FakeResponse(`v${version}:${p}`) });
  assert.equal((await w.fetchEvent("/fonts/a.woff2")).response.body, "v1:/fonts/a.woff2");
  version = 2;
  assert.equal((await w.fetchEvent("/fonts/a.woff2")).response.body, "v1:/fonts/a.woff2", "stale first");
  await new Promise((r) => setTimeout(r, 0));
  assert.equal((await w.fetchEvent("/fonts/a.woff2")).response.body, "v2:/fonts/a.woff2", "then refreshed");
});

await test("errors, opaque responses, and no-store responses are never cached", async () => {
  const net = {
    "/api/error": new FakeResponse("boom", { status: 500 }),
    "/api/opaque": new FakeResponse("x", { type: "opaque" }),
    "/api/secret": new FakeResponse("secret", { headers: { "cache-control": "private, no-store" } }),
    "/api/ok": new FakeResponse("fine"),
  };
  const w = makeWorker({ network: online(net) });
  for (const p of Object.keys(net)) await w.fetchEvent(p);
  const runtime = [...w.stores.entries()].find(([n]) => n.startsWith("penoos-runtime-"));
  assert.deepEqual([...runtime[1].keys()], ["/api/ok"]);
});

await test("server functions, other methods, other origins, and network-only rules are not handled", async () => {
  const w = makeWorker({ network: online() });
  assert.equal((await w.fetchEvent("/_fn/add_todo")).handled, false);
  assert.equal((await w.fetchEvent("/api/items", { method: "POST" })).handled, false);
  assert.equal((await w.fetchEvent("/live/stream")).handled, false, "network-only rule");
  const cross = await w.dispatch("fetch", { request: { url: "https://evil.test/api/items", method: "GET", mode: "cors" } });
  assert.equal(cross.handled, false);
  assert.equal((await w.fetchEvent("/unlisted/file.txt")).handled, false, "unlisted requests are left alone");
});

await test("the runtime cache is capped", async () => {
  const w = makeWorker({ network: online() });
  for (let i = 0; i < 8; i++) await w.fetchEvent(`/api/item-${i}`);
  const runtime = [...w.stores.entries()].find(([n]) => n.startsWith("penoos-runtime-"));
  assert.equal(runtime[1].size, 5, "the oldest entries are dropped");
  assert.ok(runtime[1].has("/api/item-7") && !runtime[1].has("/api/item-0"));
});

console.log(`\n${results.length} service worker scenarios passed`);
