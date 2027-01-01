// The three ways to choose the look: as Windows is set, always light, always dark.
//
// The choice is one attribute on the <html> element. The colours stay in the CSS file, written
// once: light-dark() in it follows the attribute. Where the choice is kept between two starts
// of the program is for the window to decide; nothing is kept here.

const ATTRIBUTE = "data-theme";

/**
 * Sets the choice. "system" follows Windows.
 * @param {"system" | "light" | "dark"} choice
 * @param {HTMLElement} [root]
 */
export function chooseTheme(choice, root = document.documentElement) {
  if (choice === "light" || choice === "dark") root.setAttribute(ATTRIBUTE, choice);
  else root.removeAttribute(ATTRIBUTE);
}

/**
 * The choice as it is set now.
 * @param {HTMLElement} [root]
 * @returns {"system" | "light" | "dark"}
 */
export function chosenTheme(root = document.documentElement) {
  const value = root.getAttribute(ATTRIBUTE);
  return value === "light" || value === "dark" ? value : "system";
}

/**
 * Whether the place of an element is light or dark right now, whatever decided it: Windows,
 * the choice, or a "color-scheme" of its own. The element must be in the page.
 * @param {Element} [element]
 * @returns {"light" | "dark"}
 */
export function shownTheme(element = document.documentElement) {
  const probe = document.createElement("span");
  probe.style.cssText = "display:none;color:light-dark(rgb(1 1 1),rgb(2 2 2))";
  element.append(probe);
  const dark = getComputedStyle(probe).color === "rgb(2, 2, 2)";
  probe.remove();
  return dark ? "dark" : "light";
}

/**
 * Calls back when the look may have changed: Windows changed its mode, or the choice changed.
 * What takes its colours as values and not by name, as the terminal does, asks again then.
 * @param {() => void} callback
 * @param {HTMLElement} [root]
 * @returns {() => void} a function that stops the watching
 */
export function onThemeChange(callback, root = document.documentElement) {
  const windows = matchMedia("(prefers-color-scheme: dark)");
  const changed = () => callback();
  const choice = new MutationObserver(changed);
  windows.addEventListener("change", changed);
  choice.observe(root, { attributes: true, attributeFilter: [ATTRIBUTE] });
  return () => {
    windows.removeEventListener("change", changed);
    choice.disconnect();
  };
}
