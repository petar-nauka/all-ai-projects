import MarkdownIt from "markdown-it";
import { W } from "./words.ts";

// Tags written in the text are shown as text. No link gets an address that the window could
// follow by itself and no picture gets a source: the preview asks before anything is opened, and
// puts in only the pictures that are files of the project.
const md = new MarkdownIt({ html: false, linkify: true });
md.linkify.set({ fuzzyLink: false, fuzzyEmail: false });
// A link of a forbidden kind is shown as a link too, so that a click can say why it stays shut.
md.validateLink = () => true;
md.normalizeLink = (link) => link; // the Rust side and `where` read it as it is written

const safe = md.utils.escapeHtml;
const given = (token: { attrGet(name: string): unknown } | undefined, name: string) => safe(String(token?.attrGet(name) ?? ""));
md.renderer.rules.link_open = (tokens, i) => {
  const link = given(tokens[i], "href");
  return `<a role="link" tabindex="0" data-link="${link}" title="${link}">`;
};
md.renderer.rules.image = (tokens, i) => {
  const words = tokens[i]?.content;
  const source = given(tokens[i], "src");
  return `<span class="picture" data-picture="${source}" title="${source}">${words ? W.picture.wordOf(safe(words)) : W.picture.word}</span>`;
};

md.core.ruler.push("boxes", ({ tokens }) => {
  tokens.forEach((token, i) => {
    const first = token.children?.[0];
    if (!first || tokens[i - 2]?.type !== "list_item_open") return;
    first.content = first.content.replace(/^\[([ xX])\] /, (_, mark) => (mark === " " ? "☐ " : "☑ "));
  });
});

export function render(text: string): string {
  // The settings that some files have at the top, between two lines of dashes.
  return md.render(text.replace(/^---\n([\s\S]*?\n)---(?=\n|$)/, "```\n$1```"));
}

/** Where a link in a file of `folder` leads: to the web, to a path of the project, or nowhere
 * that is opened from here. */
export function where(link: string, folder: string): { web?: string; path?: string } {
  if (/^https?:\/\//i.test(link)) return { web: link };
  let path = link.replace(/[?#].*$/s, "");
  try {
    path = decodeURIComponent(path);
  } catch {
    // A percent sign that stands for itself.
  }
  path = path.replaceAll("\\", "/");
  if (!path || path.startsWith("//") || /^[a-z][a-z\d+.-]*:/i.test(path)) return {};
  const names = path.startsWith("/") ? [] : folder.split("/").filter(Boolean);
  for (const name of path.split("/")) {
    if (name === "..") {
      if (!names.length) return {};
      names.pop();
    } else if (name && name !== ".") {
      names.push(name);
    }
  }
  return { path: names.join("/") };
}
