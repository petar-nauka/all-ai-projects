// A page with a terminal and places to write in, for keyboard.test.mjs. The Rust side is made up
// here: a start waits until the test lets it be done or fail, and what goes to a program is kept.
import { mount } from "svelte";
import { TerminalPanel, terminalAt } from "../../src/index.ts";

let calls = 0;
let opening = [];
const page = {
  written: "",
  get waits() {
    return opening.length;
  },
  done: () => opening.shift().yes(++calls),
  fails: () => opening.shift().no("Програмата не беше намерена"),
};
const answers = {
  open: () => new Promise((yes, no) => opening.push({ yes, no })),
  write: ({ text }) => void (page.written += text),
  keep: () => true,
  kept: () => null,
  state: () => ({ state: "alive", code: null, running: 1 }),
};
window.__TAURI_INTERNALS__ = {
  metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
  transformCallback: () => ++calls,
  unregisterCallback() {},
  invoke: async (command, given) => answers[command.replace("plugin:desk-terminal|", "")]?.(given) ?? null,
};
mount(TerminalPanel, { target: document.querySelector("#app"), props: { program: "made-up", place: "one", head: false, waits: true } });
page.screen = terminalAt("one", "made-up");
document.querySelector("#press").onclick = () => void page.screen.start();
window.page = page;
