// Module-swap spike harness. Run from the repository root:
//   node examples/module-swap-spike/swap-test.mjs
//
// Builds the v1 and v2 logic modules for wasm32, instantiates them over one
// shared WebAssembly.Memory, and checks that swapping modules keeps the state.

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import assert from "node:assert/strict";

const root = fileURLToPath(new URL("../../", import.meta.url));
const wasmPath = join(
  root,
  "target/wasm32-unknown-unknown/release/penoos_ui_module_swap_spike.wasm",
);

// Host-reserved state address (2 MiB). If a logic module's data segments or
// stack overlapped this address, the swap checks below would fail.
const STATE_PTR = 0x200000;

function buildModule(features) {
  const args = [
    "build",
    "-p",
    "penoos-ui-module-swap-spike",
    "--target",
    "wasm32-unknown-unknown",
    "--release",
  ];
  if (features) args.push("--features", features);
  execFileSync("cargo", args, { cwd: root, stdio: "inherit" });
  return readFileSync(wasmPath);
}

async function instantiate(bytes, memory) {
  const { instance } = await WebAssembly.instantiate(bytes, {
    env: { memory },
  });
  return instance.exports;
}

const v1Bytes = buildModule(null);
const v2Bytes = buildModule("v2");

// 4 MiB: enough for the default 1 MiB stack, the data segments, and the state.
const memory = new WebAssembly.Memory({ initial: 64 });
const view = new DataView(memory.buffer);
view.setUint32(STATE_PTR, 0, true);

let failures = 0;
function check(name, fn) {
  try {
    fn();
    console.log(`ok   ${name}`);
  } catch (err) {
    failures += 1;
    console.error(`FAIL ${name}\n     ${err.message}`);
  }
}

const v1 = await instantiate(v1Bytes, memory);
check("v1 reports version 1", () => {
  assert.equal(v1.version(), 1);
});
check("v1 advances state by 1 per call", () => {
  assert.equal(v1.step(STATE_PTR), 1);
  assert.equal(v1.step(STATE_PTR), 2);
  assert.equal(v1.step(STATE_PTR), 3);
});

// Swap: a new instance on the same memory. Nothing is copied or reset.
const v2 = await instantiate(v2Bytes, memory);
check("v2 reports version 2 after swap", () => {
  assert.equal(v2.version(), 2);
});
check("swap keeps state (v2 continues from 3)", () => {
  assert.equal(v2.step(STATE_PTR), 13);
  assert.equal(new DataView(memory.buffer).getUint32(STATE_PTR, true), 13);
});

// Swap back: v1 must see the state written by v2.
const v1Again = await instantiate(v1Bytes, memory);
check("swap back keeps state (v1 continues from 13)", () => {
  assert.equal(v1Again.step(STATE_PTR), 14);
});

if (failures > 0) {
  console.error(`${failures} check(s) failed`);
  process.exit(1);
}
console.log("module-swap spike: all checks passed");
