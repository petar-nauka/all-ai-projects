// How the buttons of a panel stand to `project-desk/theme/controls.css`: read in the sources by
// `faultsOf`, and looked at in an open trial window by `forms`. For this panel, the table, the tasks
// and the overview.
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parse } from "svelte/compiler";

/** The buttons of the files panel whose sign is known without words, by their `data-do`. Every
 * other button keeps its words: the lists are in work/2026-12-28-lighter-controls/report.md. */
export const SIGNS = {
  file: "new-file",
  folder: "new-folder",
  refresh: "again",
  inside: "search",
  more: "menu",
  "tabs-left": "left",
  "tabs-right": "right",
  close: "close",
  preview: "preview",
};
/** A tab, a row of a menu and a row of a list are buttons for the browser and no controls. The
 * rows of the search, of the tables, of the questions to several, of the tasks and of the faults in a text,
 * and of the overview. */
export const ROWS = ["data-hit", "data-table", "data-question", "data-task", "data-line", "data-row"];
const ROLES = ["tab", "menuitem"];
/** What `controls.css` says, and a panel no longer does. */
const LOOK = /^(padding|height|min-height|border|background|color$|font|line-height|opacity|cursor|filter|outline|box-shadow)/;

const said = (button, name) => button.attributes.find((a) => a.name === name);
/** The value of an attribute that is only text; `true` for one with something worked out in it. */
function value(button, name) {
  const found = said(button, name);
  if (!found) return undefined;
  const parts = [found.value].flat();
  return parts.length === 1 && parts[0].type === "Text" ? parts[0].data : true;
}

/** What a button may be: its kind, or both of a choice between two (`… ? "main" : "quiet"`). */
function kindsOf(button) {
  const given = [said(button, "data-control")?.value].flat()[0]?.expression;
  if (given?.type !== "ConditionalExpression") return [value(button, "data-control")];
  return [given.consequent, given.alternate].map((one) => one.value);
}

function walk(node, see, seen = new Set()) {
  if (!node || typeof node !== "object" || seen.has(node)) return;
  seen.add(node);
  if (Array.isArray(node)) return node.forEach((n) => walk(n, see, seen));
  if (node.type) see(node);
  for (const [key, inside] of Object.entries(node)) if (key !== "metadata") walk(inside, see, seen);
}

/** The last part of a selector, which says what the rule is for; `:global(…)` taken off. */
function target(selector) {
  let depth = 0;
  let from = 0;
  const whole = selector.trim().replace(/^:global\((.*)\)$/s, "$1").trim();
  [...whole].forEach((letter, i) => {
    if ("([".includes(letter)) depth++;
    else if (")]".includes(letter)) depth--;
    else if (!depth && /[\s>+~]/.test(letter)) from = i + 1;
  });
  return whole.slice(from);
}
/** Cut at the commas that are not inside brackets. */
function each(selectors) {
  let depth = 0;
  return [...selectors].reduce((all, letter) => {
    if ("([".includes(letter)) depth++;
    if (")]".includes(letter)) depth--;
    if (letter === "," && !depth) all.push("");
    else all[all.length - 1] += letter;
    return all;
  }, [""]);
}

/** What is wrong with the buttons in the components of this folder. */
export function faultsOf(folder, signs = SIGNS, rows = ROWS) {
  const faults = [];
  for (const file of readdirSync(folder).filter((f) => f.endsWith(".svelte"))) {
    const source = readFileSync(join(folder, file), "utf8");
    const { fragment, css } = parse(source, { modern: true });
    const controls = [];
    walk(fragment, (node) => {
      if (node.type !== "RegularElement" || node.name !== "button") return;
      if (rows.some((r) => said(node, r)) || ROLES.includes(value(node, "role"))) return;
      const line = source.slice(0, node.start).split("\n").length;
      const wrong = (what) => faults.push(`${file}:${line}: ${what}`);
      const kinds = kindsOf(node);
      const [kind] = kinds;
      controls.push(node);
      if (kind === undefined) return wrong("a button without a kind");
      const none = kinds.find((k) => !["main", "quiet", "sign"].includes(k));
      if (none !== undefined) return wrong(`no such kind: ${none}`);
      if (kind !== "sign") return;
      if (!said(node, "aria-label") || !said(node, "title")) wrong("a sign alone without its name");
      if (said(node, "data-tone")) wrong("a sign with the tone of danger");
      const shown = node.fragment.nodes.filter((n) => n.type !== "Text" || n.data.trim());
      const drawn = shown.length === 1 && shown[0].name === "Sign" && value(shown[0], "name");
      const name = value(node, "data-do");
      if (!signs[name]) wrong("a sign on a button that must keep its words");
      else if (drawn !== signs[name]) wrong(`not the sign of its own: ${signs[name]}`);
    });
    if (!css || !controls.length) continue;
    // Every word in the class of a button, with what is only a place taken out below by its rules.
    const classes = controls.flatMap((c) => {
      const has = said(c, "class");
      return has ? (source.slice(has.start, has.end).replace(/^class=/, "").match(/[\w-]+/g) ?? []) : [];
    });
    walk(css.children, (rule) => {
      if (rule.type !== "Rule") return;
      const own = each(source.slice(rule.prelude.start, rule.prelude.end)).filter((s) => {
        const last = target(s);
        if (last.includes(":not([data-control])")) return false;
        return /(^|[^\w.#-])button\b/.test(last) || /\[(data-(control|do|way|bin|answer|part|view|group|tone)|aria-pressed)\b/.test(last) || classes.some((c) => new RegExp(`\\.${c}(?![\\w-])`).test(last));
      });
      if (!own.length) return;
      for (const { type, property } of rule.block.children)
        if (type === "Declaration" && LOOK.test(property)) faults.push(`${file}: ${own[0].trim()} says ${property}, which is for controls.css`);
    });
  }
  return faults;
}

/** The three variants, as the switch of the trial windows has them. */
export const FORMS = ["lined", "plain", "compact"];
/** The least contrast of what can be pressed and of what is switched off, as measured in
 * work/2026-12-28-lighter-controls/checks/contrast.txt. */
const LEAST = { on: 4.53, off: 3.2 };

/** What is seen of the buttons on the page now. Runs in the page. */
const LOOKED = (inside, signs, least, rows) => {
  const faults = [];
  const open = [...document.querySelectorAll("dialog[open]")].at(-1);
  const root = open ?? document.querySelector(inside);
  const now = document.activeElement;
  const pen = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
  const rgba = (colour) => {
    pen.clearRect(0, 0, 1, 1);
    pen.fillStyle = colour;
    pen.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = pen.getImageData(0, 0, 1, 1).data;
    return [r, g, b, a / 255];
  };
  const over = ([r, g, b, a], [x, y, z]) => [r * a + x * (1 - a), g * a + y * (1 - a), b * a + z * (1 - a), 1];
  const ground = (e) => {
    if (!e) return [255, 255, 255, 1];
    const own = rgba(getComputedStyle(e).backgroundColor);
    return own[3] === 1 ? own : over(own, ground(e.parentElement));
  };
  const light = (c) => {
    const [r, g, b] = c.slice(0, 3).map((x) => (x / 255 <= 0.04045 ? x / 255 / 12.92 : ((x / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const ratio = (a, b) => (Math.max(light(a), light(b)) + 0.05) / (Math.min(light(a), light(b)) + 0.05);
  const SAME = ["paddingTop", "paddingRight", "paddingBottom", "paddingLeft", "minWidth", "minHeight", "height", "borderTopWidth", "borderTopStyle", "borderTopColor", "borderTopLeftRadius", "backgroundColor", "color", "fontSize", "fontWeight", "lineHeight", "opacity", "cursor", "boxShadow"];
  let [on, off, small, seen] = [99, 99, 99, 0];
  const mains = [];
  for (const e of root.querySelectorAll("button")) {
    const name = `${e.className.replace(/\s*svelte-\w+/g, "")} ${Object.entries(e.dataset).map((d) => d.join("=")).join(" ")} „${e.innerText.trim()}“`.trim();
    if (["tab", "menuitem"].includes(e.getAttribute("role")) || rows.some((r) => e.hasAttribute(r)) || !e.checkVisibility()) continue;
    const kind = e.dataset.control;
    if (!["main", "quiet", "sign"].includes(kind)) {
      faults.push(`${name}: no kind`);
      continue;
    }
    seen++;
    if (kind === "main") mains.push(name);
    if (kind === "sign") {
      if (!e.getAttribute("aria-label") || !e.title) faults.push(`${name}: a sign alone without its name`);
      if (!signs[e.dataset.do] && !("part" in e.dataset)) faults.push(`${name}: a sign on a button that must keep its words`);
    }
    const box = e.getBoundingClientRect();
    small = Math.min(small, box.width, box.height);
    if (box.width < 23.99 || box.height < 23.99) faults.push(`${name}: ${box.width} by ${box.height}`);

    // The same button with nothing of the panel on it.
    const [has, bare] = [getComputedStyle(e), document.createElement("button")];
    for (const a of ["data-control", "data-tone", "aria-pressed", "aria-haspopup", "aria-expanded", "aria-label", "title", "disabled"]) if (e.hasAttribute(a)) bare.setAttribute(a, e.getAttribute(a));
    for (const p of ["--control-ink", "--control-ink-over", "--control-edge"]) if (has.getPropertyValue(p)) bare.style.setProperty(p, has.getPropertyValue(p));
    bare.style.position = "fixed";
    bare.style.visibility = "hidden";
    document.body.append(bare);
    const should = getComputedStyle(bare);
    const wrong = SAME.filter((p) => has[p] !== should[p] && !(p === "borderTopColor" && e.matches(":focus-visible")));
    if (wrong.length) faults.push(`${name}: the panel wins with ${wrong.map((p) => `${p} ${has[p]} for ${should[p]}`).join(", ")}`);
    bare.remove();

    // `opacity` lays the words over what is under the button.
    const under = ground(e);
    const words = rgba(has.color);
    const contrast = ratio(over([...words.slice(0, 3), words[3] * Number(has.opacity)], under), under);
    if (e.disabled) off = Math.min(off, contrast);
    else on = Math.min(on, contrast);
    if (contrast + 0.005 < (e.disabled ? least.off : least.on)) faults.push(`${name}: ${contrast.toFixed(2)} to 1`);

    if (e.disabled) continue;
    const cut = (r) => {
      for (let p = e.parentElement; p; p = p.parentElement) {
        const b = p.getBoundingClientRect();
        const { overflow, overflowClipMargin } = getComputedStyle(p);
        const more = overflow === "clip" ? parseFloat(overflowClipMargin) || 0 : 0;
        if (overflow !== "visible" && (r.left < b.left - more || r.right > b.right + more || r.top < b.top - more || r.bottom > b.bottom + more)) return true;
      }
      return false;
    };
    if (cut(box)) continue; // scrolled out of its row
    document.activeElement?.blur(); // what has the focus already does not get it again
    e.focus({ focusVisible: true });
    const ring = getComputedStyle(e);
    if (document.activeElement !== e || ring.outlineStyle !== "solid" || parseFloat(ring.outlineWidth) < 2) faults.push(`${name}: the keyboard on it is not seen`);
    else if (cut({ left: box.left - 3, right: box.right + 3, top: box.top - 3, bottom: box.bottom + 3 })) faults.push(`${name}: the ring of the keyboard is cut`);
  }
  now?.focus?.();
  if (mains.length > 1) faults.push(`${mains.length} main buttons: ${mains.join(", ")}`);
  return { faults: [...new Set(faults)], on, off, small, seen };
};

/** For a trial window: `place(what)` looks at every button on the page in the three variants, in
 * both looks, light and dark. `inside`: the element of the panel. A dialog that is open is the place. */
export function forms(w, check, choose, inside, signs = SIGNS, rows = ROWS) {
  const all = { on: 99, off: 99, small: 99, places: 0 };
  const set = (form) => w.js(`(()=>{const e=document.querySelector("#forms");e.value="${form}";e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  const look = (at = inside) => w.js(`(${LOOKED})(${JSON.stringify(at)},${JSON.stringify(signs)},${JSON.stringify(LEAST)},${JSON.stringify(rows)})`);
  async function place(what, at) {
    // The mouse stands on no button.
    await w.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
    const faults = [];
    let seen;
    for (const colours of ["modern", "2026"])
      for (const theme of ["light", "dark"]) {
        await choose(colours, theme);
        for (const form of FORMS) {
          await set(form);
          const found = await look(at);
          faults.push(...found.faults.map((f) => `${form}, ${colours}, ${theme}: ${f}`));
          for (const n of ["on", "off", "small"]) all[n] = Math.min(all[n], found[n]);
          seen = found.seen;
        }
      }
    await set("plain");
    await choose("modern", "system");
    all.places++;
    check(`${what}: ${seen} buttons in three variants, both looks, light and dark`, [seen > 0, faults], [true, []]);
  }
  const told = () => `${all.places} places; the lowest contrast ${all.on.toFixed(2)} to 1, switched off ${all.off.toFixed(2)}; the smallest side ${all.small}`;
  return { place, look, set, told };
}

if (process.argv[1] && resolve(process.argv[1]) === import.meta.filename) {
  const faults = faultsOf(resolve(process.argv[2]), process.argv[3] === "words" ? {} : SIGNS);
  console.log(faults.join("\n") || "no faults");
}
