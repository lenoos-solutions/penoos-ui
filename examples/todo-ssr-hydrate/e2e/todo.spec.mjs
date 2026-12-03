// Browser test for the todo SSR + hydration example.
//
// Run: ./build.sh && cd e2e && npm install && npm test
// Needs a Chrome or Chromium binary: set CHROME_PATH, or `google-chrome` is used.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../../..");
const dist = path.resolve(here, "../dist");

/** Starts the Rust server on a free port and resolves to its base URL and a stop function. */
function startServer() {
  return new Promise((resolve, reject) => {
    const child = spawn(
      "cargo",
      ["run", "-q", "-p", "penoos-ui-todo-ssr-hydrate", "--bin", "server", "--", "--addr", "127.0.0.1:0", "--static", dist],
      { cwd: root, stdio: ["ignore", "pipe", "inherit"] },
    );
    let output = "";
    child.stdout.on("data", (chunk) => {
      output += chunk;
      const match = output.match(/listening on (http:\/\/\S+)/);
      if (match) resolve({ base: match[1], stop: () => child.kill() });
    });
    child.on("exit", (code) => reject(new Error(`the server exited early with code ${code}`)));
  });
}

/** Sends a raw request, so the test can set headers a browser would not allow. */
function rawRequest(base, { method, urlPath, headers, body }) {
  return new Promise((resolve, reject) => {
    const req = http.request(new URL(urlPath, base), { method, headers }, (res) => {
      let text = "";
      res.on("data", (c) => (text += c));
      res.on("end", () => resolve({ status: res.statusCode, headers: res.headers, text }));
    });
    req.on("error", reject);
    req.end(body);
  });
}

const results = [];
async function step(name, fn) {
  await fn();
  results.push(name);
  console.log(`ok - ${name}`);
}

const { base, stop } = await startServer();
const browser = await chromium.launch({
  executablePath: process.env.CHROME_PATH || "/usr/bin/google-chrome",
  headless: true,
});

try {
  await step("the server sends the todos and the embedded data without any script", async () => {
    const page = await rawRequest(base, { method: "GET", urlPath: "/", headers: {} });
    assert.equal(page.status, 200);
    assert.match(page.text, /<li>Hydrate this page<\/li>/);
    assert.match(page.text, /id="penoos-data"/);
    assert.match(page.headers["content-security-policy"], /script-src 'self'/);
    assert.equal(page.headers["x-content-type-options"], "nosniff");
  });

  const context = await browser.newContext();
  const page = await context.newPage();
  const problems = [];
  const calls = [];
  page.on("pageerror", (e) => problems.push(`pageerror: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && problems.push(`console: ${m.text()}`));
  page.on("request", (r) => r.url().includes("/_fn/") && calls.push(`${r.method()} ${new URL(r.url()).pathname}`));

  await step("the page hydrates and does not refetch the data it already has", async () => {
    await page.goto(base);
    await page.waitForSelector('#app[data-hydrated="true"]');
    assert.deepEqual(calls, [], "no server function call on first load");
    assert.equal(await page.locator("li").count(), 2);
  });

  await step("a hydrated page adds a todo through a server function", async () => {
    await page.getByLabel("New todo").fill("Ship it");
    await page.getByRole("button", { name: "Add" }).click();
    await page.getByText("Ship it", { exact: true }).waitFor();
    assert.deepEqual(calls, ["POST /_fn/add_todo"]);
    assert.equal(await page.getByLabel("New todo").inputValue(), "", "the field is cleared");
  });

  await step("the new todo is in the next server render", async () => {
    const html = (await rawRequest(base, { method: "GET", urlPath: "/", headers: {} })).text;
    assert.match(html, /<li>Ship it<\/li>/);
    await page.reload();
    await page.waitForSelector('#app[data-hydrated="true"]');
    assert.equal(await page.locator("li").count(), 3);
  });

  await step("a hostile title is shown as text and never runs", async () => {
    const hostile = "<img src=x onerror=window.__pwned=1>";
    await page.getByLabel("New todo").fill(hostile);
    await page.getByRole("button", { name: "Add" }).click();
    await page.getByText(hostile, { exact: true }).waitFor();
    await page.reload();
    await page.waitForSelector('#app[data-hydrated="true"]');
    assert.equal(await page.getByText(hostile, { exact: true }).count(), 1);
    assert.equal(await page.locator("li img").count(), 0);
    assert.equal(await page.evaluate(() => window.__pwned), undefined);
  });

  await step("cross-origin and form-style calls are refused", async () => {
    const call = (headers) =>
      rawRequest(base, {
        method: "POST",
        urlPath: "/_fn/add_todo",
        headers: { host: new URL(base).host, ...headers },
        body: '{"title":"nope"}',
      });
    assert.equal((await call({ "content-type": "application/json", origin: "https://evil.test" })).status, 403);
    assert.equal((await call({ "content-type": "text/plain" })).status, 415);
    assert.equal((await call({ "content-type": "application/json", "sec-fetch-site": "cross-site" })).status, 403);
    const html = (await rawRequest(base, { method: "GET", urlPath: "/", headers: {} })).text;
    assert.ok(!html.includes("nope"));
  });

  await step("static files stay inside dist", async () => {
    assert.equal((await rawRequest(base, { method: "GET", urlPath: "/init.js", headers: {} })).status, 200);
    for (const bad of ["/../Cargo.toml", "/%2e%2e/Cargo.toml", "/.git/config"]) {
      const res = await rawRequest(base, { method: "GET", urlPath: bad, headers: {} });
      assert.ok([400, 404].includes(res.status), `${bad} gave ${res.status}`);
    }
  });

  assert.deepEqual(problems, [], "the page logged no errors");
  console.log(`\n${results.length} steps passed`);
} finally {
  await browser.close();
  stop();
}
