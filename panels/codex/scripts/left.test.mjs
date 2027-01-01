// The check of the trials that nothing of the window is left: it finds a process that is really left,
// and does not ask Windows for all of them. Nothing here is a window.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { test } from "node:test";
import { family, left, sleep } from "./window.mjs";

/** A program that starts another one and stays, as a window does; the other outlives it. */
const CHILD = `setInterval(() => {}, 1000)`;
const PARENT = `require("child_process").spawn(process.execPath, ["-e", ${JSON.stringify(CHILD)}], { detached: true, stdio: "ignore" }); ${CHILD}`;

test("a process that is left is found by the check, and one that has ended is not", async () => {
  const parent = spawn(process.execPath, ["-e", PARENT], { stdio: "ignore", windowsHide: true });
  let all = [];
  for (let i = 0; i < 50 && all.filter((p) => p.name === "node.exe").length < 2; i++) {
    await sleep(100);
    all = family(parent.pid);
  }
  const child = all.find((p) => p.name === "node.exe" && p.id !== parent.pid);
  try {
    assert.ok(child, JSON.stringify(all));
    parent.kill();
    const still = await left(all, 3_000);
    assert.deepEqual(still.map((p) => p.id), [child.id]);
    // The same number with another beginning is of another program.
    assert.deepEqual(await left([{ ...child, at: child.at - 10_000_000 }], 0), []);
  } finally {
    if (child) process.kill(child.id);
  }
  assert.deepEqual(await left(all, 30_000), []);
});
