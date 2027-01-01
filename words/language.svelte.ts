// The language of the window. Only the window takes this file; the panels take both.ts.
import type { Language } from "./both";

const now = $state<{ language: Language }>({ language: "bg" });
globalThis.deskLanguage = () => now.language;

/** What is on the screen changes at once. The choice is kept by the Rust side. */
export function speak(language: Language) {
  now.language = language;
  if (typeof document !== "undefined") document.documentElement.lang = language;
}
