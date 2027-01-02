// Whether every button of the window has its form from project-desk/theme/controls.css, looked at
// on the page as it is now: in the three variants, both looks, light and dark. Used by every
// trial when TRIAL_FORMS names a folder: then each of its pictures is measured. The sources are
// read by forms.test.mjs.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inFour, PANELS } from "./contrast.mjs";

/** The buttons of the window that are a sign alone, by their `data-do`, each with its sign. Every
 * other one keeps its words. The signs of the programs, by `data-new`, have their words too while
 * there is room. */
export const SIGNS = { more: "menu", "tab-menu": "menu", "close-tab": "close", "close-project": "close", "add-project": "add", fold: "fold", "version-read": "close", "other-codex-read": "close", "half-away": "close", "missed-off": "close", "ending-off": "close" };
/** Buttons that are none of these forms: the end of a row of tabs, a folded place, a row of a list, and the name of
 * a project, which is a link; a line of the menu of the window; and „Проекти“, a sign on the ground of the window's own pages. With the tabs and the rows of a menu, by their role. */
export const OTHERS = ["data-row", "data-end", "data-unfold", "data-link", "data-page", "data-system"];
export const VARIANTS = ["lined", "plain", "compact"];
/** The least contrast of what can be pressed and of what is switched off, from
 * work/2026-12-28-lighter-controls/checks/contrast.txt. */
const LEAST = { on: 4.53, off: 3.2 };
/** Within each of these no more than one button is filled. */
const PLACES = "dialog, [popover], form, li, .ask, .check, .line, .step, section.request, .before-start, header, footer, nav, .page, .sessions-row";

const LOOKED = (signs, others, least, places, panels) => {
  const faults = [];
  const all = [];
  const olds = {};
  const pen = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });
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
  const classes = (e) => [...e.classList].filter((c) => !/^(s|svelte)-/.test(c)).map((c) => `.${c}`).join("");
  /** Whether something between it and the edge of the window cuts this box. */
  const cut = (e, r) => {
    if (r.left < 0 || r.top < 0 || r.right > innerWidth || r.bottom > innerHeight) return true;
    for (let p = e.parentElement; p; p = p.parentElement) {
      const b = p.getBoundingClientRect();
      const { overflow, overflowClipMargin } = getComputedStyle(p);
      const more = overflow === "clip" ? parseFloat(overflowClipMargin) || 0 : 0;
      if (overflow !== "visible" && (r.left < b.left - more || r.right > b.right + more || r.top < b.top - more || r.bottom > b.bottom + more)) return true;
      // Over everything else: nothing outside cuts it.
      if (p.matches("dialog, [popover]")) return false;
    }
    return false;
  };
  const mains = new Map();
  for (const e of document.querySelectorAll("button")) {
    if (["tab", "menuitem"].includes(e.getAttribute("role")) || others.some((o) => e.hasAttribute(o))) continue;
    if (!e.checkVisibility({ visibilityProperty: true, opacityProperty: true }) || !e.getClientRects().length) continue;
    const kind = e.dataset.control;
    const known = ["main", "quiet", "sign"].includes(kind);
    const panel = !kindOfWindow(e) && e.closest(panels);
    if (panel) {
      const name = panelOf(e);
      olds[name] ??= { with: 0, without: 0 };
      olds[name][known ? "with" : "without"]++;
      continue;
    }
    const at = e.closest(places);
    const where = `${at ? `${at.localName}${classes(at)}${at.dataset.what ? `[${at.dataset.what}]` : ""}` : "page"}`;
    const name = `${where}: ${e.dataset.do ?? e.dataset.new ?? e.id} „${e.innerText.trim() || e.getAttribute("aria-label")}“`;
    if (!known) {
      faults.push(`${name}: no kind`);
      continue;
    }
    if (kind === "main") mains.set(at, [...(mains.get(at) ?? []), name]);
    if (kind === "sign") {
      if (!e.getAttribute("aria-label") || !e.title) faults.push(`${name}: a sign alone without its name`);
      if (!signs[e.dataset.do] && !e.dataset.new) faults.push(`${name}: a sign on a button that must keep its words`);
      if (e.dataset.tone) faults.push(`${name}: a sign with the tone of danger`);
    }
    const box = e.getBoundingClientRect();
    if (box.width < 23.99 || box.height < 23.99) faults.push(`${name}: ${box.width} by ${box.height}`);

    // The same button with nothing of the window on it. Under the mouse it is another one.
    const has = getComputedStyle(e);
    if (!e.matches(":hover, :active")) {
      const bare = document.createElement("button");
      for (const a of ["data-control", "data-tone", "aria-pressed", "aria-haspopup", "aria-expanded", "aria-label", "title", "disabled"]) if (e.hasAttribute(a)) bare.setAttribute(a, e.getAttribute(a));
      for (const p of ["--control-ink", "--control-ink-over", "--control-edge"]) if (has.getPropertyValue(p)) bare.style.setProperty(p, has.getPropertyValue(p));
      bare.style.position = "fixed";
      bare.style.visibility = "hidden";
      document.body.append(bare);
      const should = getComputedStyle(bare);
      const wrong = SAME.filter((p) => has[p] !== should[p] && !(p === "borderTopColor" && e.matches(":focus-visible")));
      if (wrong.length) faults.push(`${name}: the window wins with ${wrong.map((p) => `${p} ${has[p]} for ${should[p]}`).join(", ")}`);
      bare.remove();
    }

    const under = ground(e);
    const ink = rgba(has.color);
    const contrast = ratio(over([...ink.slice(0, 3), ink[3] * Number(has.opacity)], under), under);
    if (contrast + 0.005 < (e.disabled ? least.off : least.on)) faults.push(`${name}: ${contrast.toFixed(2)} to 1`);
    all.push({ where, name, kind, off: e.disabled, contrast, side: Math.min(box.width, box.height) });

    // Drawn as with the keyboard on it, which then stays where it is.
    if (e.disabled || cut(e, box)) continue;
    const was = e.getAttribute("data-show");
    e.setAttribute("data-show", `${was ?? ""} keyboard`);
    const ring = getComputedStyle(e);
    if (ring.outlineStyle !== "solid" || parseFloat(ring.outlineWidth) < 2) faults.push(`${name}: the keyboard on it is not seen`);
    else if (cut(e, { left: box.left - 3, right: box.right + 3, top: box.top - 3, bottom: box.bottom + 3 })) faults.push(`${name}: the ring of the keyboard is cut`);
    if (was === null) e.removeAttribute("data-show");
    else e.setAttribute("data-show", was);
  }
  for (const names of mains.values()) if (names.length > 1) faults.push(`${names.length} filled buttons in one place: ${names.join(", ")}`);
  return { faults, all, olds };

  /** What the window gives to the head and to the list of the overview is its own. In the left column the list is the panel's. */
  function kindOfWindow(e) {
    return !!e.closest(".projects:not(section, #edge .projects)") || ["add", "accounts", "diagnostics"].includes(e.id) || e.dataset.do === "look";
  }
  function panelOf(e) {
    for (const [name, at] of [["Codex", ".talk"], ["files", ".tree, .editor"], ["tasks", ".tasks"], ["changes", ".changes"], ["overview", "section.overview"], ["waiting", "section.sessions"], ["projects", "section.projects"], ["terminal", ".terminal"]]) if (e.closest(at)) return name;
    return "another panel";
  }
};

const places = new Map();
const panels = {};

/** Answers with what is wrong with the buttons of the window that are on the page now. */
export async function measureForms(w, js = w.js) {
  const faults = [];
  const was = await js(`document.documentElement.dataset.forms`);
  await inFour({ js }, async (colours, mode) => {
    for (const variant of VARIANTS) {
      // What the window does when the user chooses: the tab in front stays in sight.
      await js(`document.documentElement.dataset.forms="${variant}";document.querySelectorAll("nav .tab.front,.sessions-row .chosen").forEach(t=>t.scrollIntoView({block:"nearest",inline:"nearest"}))`);
      const seen = await js(`(${LOOKED})(${[SIGNS, OTHERS, LEAST, PLACES, PANELS].map((x) => JSON.stringify(x)).join(",")})`);
      faults.push(...seen.faults.map((f) => `${variant}, ${colours}, ${mode}: ${f}`));
      for (const { where, name, off, contrast, side } of seen.all) {
        const at = places.get(where) ?? { buttons: [], on: 99, off: 99, side: 999 };
        if (!at.buttons.includes(name)) at.buttons.push(name);
        at[off ? "off" : "on"] = Math.min(at[off ? "off" : "on"], contrast);
        at.side = Math.min(at.side, side);
        places.set(where, at);
      }
      for (const [name, n] of Object.entries(seen.olds)) {
        panels[name] ??= { with: 0, without: 0 };
        for (const k of ["with", "without"]) panels[name][k] = Math.max(panels[name][k], n[k]);
      }
    }
  });
  await js(`document.documentElement.dataset.forms=${JSON.stringify(was)};document.querySelectorAll("nav .tab.front,.sessions-row .chosen").forEach(t=>t.scrollIntoView({block:"nearest",inline:"nearest"}))`);
  return faults;
}

/** What was looked at until now, for the report. */
export function keepForms(folder, name) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, `${name}.json`), JSON.stringify({ places: Object.fromEntries(places), panels }, null, 1));
}
