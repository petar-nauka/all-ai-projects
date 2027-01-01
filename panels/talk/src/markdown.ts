import MarkdownIt from "markdown-it";
import { W } from "./words.ts";

// The rules of the preview of the files panel (`panels/files/src/markdown.ts`), in a second copy:
// the real window takes this panel through a link, and from there a path to the other panel leads
// nowhere. `scripts/markdown.test.mjs` runs both on the same texts and fails when they differ.
//
// Tags written in the text are shown as text. No link gets an address that the window could
// follow by itself and no picture gets a source: the preview asks before anything is opened, and
// puts in only the pictures that are files of the project.
const md = new MarkdownIt({ html: false, linkify: true });
md.linkify.set({ fuzzyLink: false, fuzzyEmail: false });
// A link of a forbidden kind is shown as a link too, so that a click can say why it stays shut.
md.validateLink = () => true;
md.normalizeLink = (link) => link; // the question before it is opened reads it as it is written

const safe = md.utils.escapeHtml;
const given = (token: { attrGet(name: string): unknown } | undefined, name: string) => safe(String(token?.attrGet(name) ?? ""));
md.renderer.rules.link_open = (tokens, i) => {
  const link = given(tokens[i], "href");
  return `<a role="link" tabindex="0" data-link="${link}" title="${link}">`;
};
md.renderer.rules.image = (tokens, i) => {
  const words = tokens[i]?.content;
  const source = given(tokens[i], "src");
  return `<span class="picture" data-picture="${source}" title="${source}">${safe(W.answer.picture(words ?? ""))}</span>`;
};

md.core.ruler.push("boxes", ({ tokens }) => {
  tokens.forEach((token, i) => {
    const first = token.children?.[0];
    if (!first || tokens[i - 2]?.type !== "list_item_open") return;
    first.content = first.content.replace(/^\[([ xX])\] /, (_, mark) => (mark === " " ? "☐ " : "☑ "));
  });
});

/** The settings that some texts have at the top, between two lines of dashes, as a block. */
const settled = (text: string) => text.replace(/^---\n([\s\S]*?\n)---(?=\n|$)/, "```\n$1```");

export function render(text: string): string {
  return md.render(settled(text));
}

/** One heading, paragraph, list, table or block of code of the text, with all that is in it. */
export type Block = {
  html: string;
  /** Where it stands in the text, up to the next one. */
  from: number;
  to: number;
  /** Of a block of code: the code itself. */
  code?: string;
};

/** The same as `render`, in pieces. */
export function blocks(text: string): Block[] {
  const env = {};
  const tokens = md.parse(settled(text), env);
  const lines = [0, ...Array.from(text.matchAll(/\r\n?|\n/g), (end) => end.index + end[0].length)];
  const all: Block[] = [];
  for (let at = 0; at < tokens.length; ) {
    const first = tokens[at]!;
    let end = at;
    let depth = 0;
    do depth += tokens[end++]!.nesting;
    while (depth > 0);
    const from = lines[first.map?.[0] ?? 0] ?? text.length;
    const last = all.at(-1);
    if (last) last.to = from;
    const html = md.renderer.render(tokens.slice(at, end), md.options, env);
    const code = first.type === "fence" || first.type === "code_block" ? { code: first.content } : {};
    all.push({ html, from, to: text.length, ...code });
    at = end;
  }
  return all;
}
