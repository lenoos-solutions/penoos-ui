// Offline and update test for the PWA example, in real Chrome.
//
// Run: cd e2e && npm install && npm test   (needs Chrome; set CHROME_PATH if it is not at
// /usr/bin/google-chrome)
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../../..");
const dist = fs.mkdtempSync(path.join(os.tmpdir(), "penoos-pwa-dist-"));

function startServer() {
  return new Promise((resolve, reject) => {
    const child = spawn(
      "cargo",
      ["run", "-q", "-p", "penoos-ui-pwa-offline", "--bin", "pwa-offline", "--", "--dist", dist, "--release", "v1"],
      { cwd: root, stdio: ["ignore", "pipe", "inherit"], env: { ...process.env, PENOOS_EXAMPLE_ADMIN: "1" } },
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
const context = await browser.newContext();
const page = await context.newPage();
const problems = [];
page.on("pageerror", (e) => problems.push(`pageerror: ${e.message}`));

const where = () => page.locator("#where").innerText();
const release = () => page.locator("#release").innerText();

try {
  await step("the first visit registers the worker and reports it is ready for offline use", async () => {
    await page.goto(base);
    assert.equal(await release(), "v1");
    await page.waitForSelector('body[data-offline-ready="true"]');
    const manifest = await (await fetch(`${base}/manifest.webmanifest`)).json();
    assert.equal(manifest.display, "standalone");
    assert.ok(manifest.icons.some((i) => i.sizes === "192x192") && manifest.icons.some((i) => i.sizes === "512x512"));
  });

  await step("the precache holds every page the app needs", async () => {
    const cached = await page.evaluate(async () => {
      const names = (await caches.keys()).filter((n) => n.startsWith("penoos-precache-"));
      const cache = await caches.open(names[0]);
      return (await cache.keys()).map((r) => new URL(r.url).pathname).sort();
    });
    for (const url of ["/", "/notes", "/offline.html", "/register.js"]) assert.ok(cached.includes(url), `${url} is cached: ${cached}`);
  });

  // The page must be controlled by the worker before the network goes away.
  await page.reload();
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null);

  await step("offline, the cached pages still load", async () => {
    await context.setOffline(true);
    await page.goto(base);
    assert.equal(await where(), "home");
    await page.goto(`${base}/notes`);
    assert.equal(await where(), "notes");
    assert.equal(await release(), "v1");
  });

  await step("offline, a page that was never visited falls back to the saved shell or offline page", async () => {
    await page.goto(`${base}/never-visited`);
    const shown = await where();
    assert.ok(["home", "You are offline, and this page is saved."].includes(shown), shown);
  });

  await step("back online, the network answers again, and the offline fallback is not used", async () => {
    await context.setOffline(false);
    const response = await page.goto(`${base}/never-visited`);
    assert.equal(response.status(), 404, "an unknown page is the server's own 404 when online");
  });

  await step("a new release waits until the user accepts it, then takes over and reloads", async () => {
    await page.goto(base);
    await page.waitForSelector('body[data-offline-ready="true"]');
    assert.equal(await release(), "v1");

    const rebuilt = await fetch(`${base}/_release?label=v2`, { method: "POST" });
    assert.equal(rebuilt.status, 200);
    await page.evaluate(() => window.__penoosRegistration.update());
    await page.waitForSelector('body[data-update="ready"]');
    assert.equal(await release(), "v1", "the running session is not swapped under the user");
    assert.equal(await page.locator("#update").isVisible(), true, "the update button appears");

    await Promise.all([page.waitForNavigation(), page.locator("#update").click()]);
    await page.waitForFunction(() => document.getElementById("release")?.innerText === "v2");
    assert.equal(await release(), "v2");
  });

  await step("after the update the old caches are gone and the new version works offline", async () => {
    await page.waitForFunction(() => navigator.serviceWorker.controller !== null);
    const names = await page.evaluate(() => caches.keys());
    const precaches = names.filter((n) => n.startsWith("penoos-precache-"));
    assert.equal(precaches.length, 1, `only the new precache remains: ${names}`);
    await context.setOffline(true);
    await page.goto(base);
    assert.equal(await release(), "v2");
    await context.setOffline(false);
  });

  assert.deepEqual(problems, [], "no page errors");
  console.log(`\n${results.length} steps passed`);
} finally {
  await browser.close();
  stop();
  fs.rmSync(dist, { recursive: true, force: true });
}
