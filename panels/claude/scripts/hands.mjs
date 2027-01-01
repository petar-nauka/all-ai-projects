// What the scripts beside this one do in the trial window: open a scene, press, write, and read
// what the stand-in was sent.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { family } from "./window.mjs";

const q = JSON.stringify;

/** Counts what holds and what does not, and says each. */
export function counter() {
  const count = { all: 0, failed: 0 };
  const check = (what, seen, expected = true) => {
    count.all++;
    const ok = q(seen) === q(expected);
    if (!ok) count.failed++;
    console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${q(expected)}\n     seen     ${q(seen)}`}`);
  };
  return { count, check };
}

/** The programs of the window that play Claude Code. */
export const played = (w) => family(w.pid).filter((p) => p.name.startsWith("desk-claude") && p.id !== w.pid);
/** Every file of the data of the window in which this text stands, in UTF-8 or as Windows writes it. */
export function holding(place, text) {
  const ways = [Buffer.from(text, "utf8"), Buffer.from(text, "utf16le")];
  return readdirSync(place, { recursive: true })
    .filter((name) => {
      const file = join(place, name);
      if (name.includes(text)) return true;
      if (!statSync(file).isFile()) return false;
      const bytes = readFileSync(file);
      return ways.some((way) => bytes.includes(way));
    })
    .map((name) => name.replaceAll("\\", "/"));
}

/** `tab` is the number of the last tab that the window has already. */
export function hands(w, tab = 0) {
  const keys = new Map();
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
  const all = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const reads = (words, inside = ".list") => w.until(`document.querySelector(${q(inside)})?.innerText.includes(${q(words)})`);
  /** The list of the files for exactly these letters: while an older one stands there, Enter waits. */
  const listed = (letters) => appears(`[data-menu=files][data-letters=${q(letters)}] [data-file]`);
  const able = (selector) => w.until(`document.querySelector(${q(selector)})?.disabled===false`);
  const press = async (name) => {
    await able(`[data-do=${name}]`);
    await w.click(`[data-do=${name}]`);
  };
  const ready = () => appears(".panel[data-ready=true]");
  const state = (words) => w.until(`document.querySelector("[data-is=state]")?.innerText===${q(words)}`);
  const last = (n, how) => w.until(`desk.standing().find(c=>c.place==="trial-${n}")?.last===${q(how)}`);
  /** Opens a scene and says "yes" for its folder if the window asks. */
  async function begin(play, line) {
    await w.js(`(()=>{const s=document.querySelector("#play");s.value=${q(play)};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
    await w.click("#add");
    const n = ++tab;
    await appears(`[data-tab="${n}"].front`);
    await w.until(`JSON.parse(localStorage.getItem("desk-claude-trial-tabs")).some(t=>t.n===${n})`);
    keys.set(n, await w.js(`JSON.parse(localStorage.getItem("desk-claude-trial-tabs")).find(t=>t.n===${n}).key`));
    if (line === undefined) return n;
    await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
    if (await has("[data-is=trust]")) await press("trust-yes");
    await ready();
    if (line) await say(line);
    return n;
  }
  /** Closes every other tab, so that the strip takes one row. */
  async function only(n) {
    for (const old of await w.js(`[...document.querySelectorAll("[data-tab]")].map(e=>+e.dataset.tab)`)) if (old !== n) await w.click(`[data-tab="${old}"] [data-do=close]`);
    await w.until(`document.querySelectorAll("[data-tab]").length===1`);
  }
  const go = (n) => w.click(`[data-tab="${n}"] [data-do=front]`);
  async function say(line) {
    await w.click(".write textarea");
    await w.type(line);
    await w.key("Enter", "Enter", 13);
  }
  /** The lines that the stand-in of this tab was sent, as they arrived. None: it was not started
   * or got nothing. */
  function sent(n) {
    let record;
    try {
      record = readFileSync(join(w.place, "homes", `${keys.get(n)}`, "record.jsonl"), "utf8");
    } catch (e) {
      if (e.code === "ENOENT") return [];
      throw e;
    }
    // The last line can still be on its way.
    return record.slice(0, record.lastIndexOf("\n") + 1).split("\n").filter(Boolean).map((line) => JSON.parse(line));
  }
  const answers = (n) => sent(n).filter((m) => m.type === "control_response").map((m) => m.response);
  const messages = (n) => sent(n).filter((m) => m.type === "user").map((m) => m.message.content);
  const stops = (n) => sent(n).filter((m) => m.request?.subtype === "interrupt").length;
  const value = () => w.js(`document.querySelector(".write textarea").value`);
  /** The folder of the project in which the scenes work. */
  const project = () => join(w.place, "Проекти", "Градина");
  /** Opens the steps of the last turn that is folded, or closes them again. */
  const work = () => w.js(`[...document.querySelectorAll("[data-do=work]")].at(-1).click()`);
  /** A made-up picture, drawn by the page itself: gives its bytes. The page keeps it under `name`. */
  const draw = async (name, type = "image/png", width = 320, height = 180) =>
    Buffer.from(
      await w.js(`(async()=>{const c=document.createElement("canvas");c.width=${width};c.height=${height};const x=c.getContext("2d");
        x.fillStyle="#eef2f8";x.fillRect(0,0,c.width,c.height);x.fillStyle="#3f8f5b";for(let i=0;i<4;i++)x.fillRect(c.width*(.08+i*.23),c.height*.35,c.width*.16,c.height*.5);
        x.fillStyle="#1b1f24";x.font=c.height/9+"px Segoe UI";x.fillText("Градината, измислена",c.width*.08,c.height*.2);
        const b=new Uint8Array(await (await new Promise(r=>c.toBlob(r,${q(type)}))).arrayBuffer());(window.made??={})[${q(name)}]=b;
        let s="";for(let i=0;i<b.length;i+=30000)s+=String.fromCharCode(...b.subarray(i,i+30000));return btoa(s)})()`),
      "base64",
    );
  /** What a paste gives the page. The clipboard of Windows is neither read nor written. `bytes`: numbers,
   * or nothing for one that was drawn under this name. */
  const paste = (name, type = "image/png", bytes) =>
    w.js(`(()=>{const d=new DataTransfer();d.items.add(new File([${bytes ? `new Uint8Array(${q(bytes)})` : `window.made[${q(name)}]`}],${q(name)},{type:${q(type)}}));
      document.querySelector(".write textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:d,bubbles:true,cancelable:true}))})()`);
  /** Files of the disk, as from the window of Windows for choosing one. */
  async function choose(files) {
    const { root } = await w.send("DOM.getDocument");
    const { nodeId } = await w.send("DOM.querySelector", { nodeId: root.nodeId, selector: ".write input[type=file]" });
    await w.send("DOM.setFileInputFiles", { files, nodeId });
  }
  /** What Windows would say of files that are dragged over the window: `over`, `gone` or `dropped`. */
  const drag = (is, paths, x, y) => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:event|emit",{event:"trial-drag",payload:${q({ is, paths, x, y })}})`);
  const middle = (selector) => w.js(`(()=>{const b=document.querySelector(${q(selector)}).getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2].map(n=>n*devicePixelRatio)})()`);
  const standing = (n) => w.js(`desk.standing().find(c=>c.place==="trial-${n}")??null`);
  /** Everything that the page gives to a program that reads the screen, in its order. */
  const heard = async () =>
    (await w.send("Accessibility.getFullAXTree")).nodes
      .filter((n) => !n.ignored)
      .map((n) => ({ id: n.nodeId, role: n.role?.value, name: n.name?.value ?? "", about: n.description?.value ?? "", ...Object.fromEntries((n.properties ?? []).map((p) => [p.name, p.value.value])) }));
  return { keys, has, text, all, appears, goes, reads, listed, able, press, ready, state, last, begin, only, go, say, sent, answers, messages, stops, heard, value, project, work, draw, paste, choose, drag, middle, standing };
}
