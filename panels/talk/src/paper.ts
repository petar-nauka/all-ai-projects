// Draws an answer as formatted text, also while it comes. Only the last block of the text is
// drawn again when more arrives: what stands above it is not touched, so nothing jumps and a
// long answer costs no more than a short one. When the answer is whole the text is read once
// more from its beginning, and only a block that came out in another way is changed.
import { type Block, blocks } from "./markdown";
import { codeQuoted } from "./quote";
import { asWritten, signs, visible } from "./visible";
import { W } from "./words";

type Drawn = Block & { node: Element };
/** The end of a block of code in the page that `markdown.ts` makes. */
const END = "</code></pre>\n";

/** The code of each block as it was written, for its button. The end of the last line is not
 * given: in a terminal it would run what was put in. */
const codes = new WeakMap<Element, string>();
export const codeOf = (button: Element) => (codes.get(button.closest(".code")!) ?? "").replace(/\n$/, "");

/** Hidden signs are written out, each in a mark of its own. */
function uncover(root: Node) {
  const texts: Text[] = [];
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) texts.push(walk.currentNode as Text);
  for (const text of texts) {
    // From the last, so that the places of the others stay true.
    for (const { at, sign, written } of signs(text.data).reverse()) {
      const mark = document.createElement("span");
      mark.className = "sign";
      mark.title = W.answer.hiddenSign;
      mark.textContent = written;
      text.splitText(at + sign.length);
      text.splitText(at).replaceWith(mark);
    }
  }
}

function button(name: string, words: string) {
  const one = document.createElement("button");
  one.type = "button";
  one.dataset.control = "quiet";
  one.dataset.do = name;
  one.textContent = words;
  return one;
}

/** `html` is made by `markdown.ts`, where every tag of the text is text. */
function make({ html }: Block): Element {
  const template = document.createElement("template");
  template.innerHTML = html;
  for (const named of template.content.querySelectorAll<HTMLElement>("[title]")) named.title = visible(named.title);
  for (const picture of template.content.querySelectorAll<HTMLElement>(".picture"))
    picture.title = W.answer.notLoaded(picture.title);
  for (const pre of template.content.querySelectorAll("pre")) {
    const inside = pre.firstElementChild;
    const language = /^language-(.+)$/.exec(inside?.className ?? "")?.[1];
    const box = document.createElement("div");
    const bar = document.createElement("div");
    const name = document.createElement("span");
    box.className = "code";
    bar.className = "bar";
    name.textContent = language ? visible(language) : W.answer.code;
    bar.append(name, button("copy-code", W.copy));
    pre.replaceWith(box);
    box.append(bar, pre);
    codes.set(box, pre.textContent ?? "");
  }
  uncover(template.content);
  return template.content.firstElementChild ?? document.createElement("p");
}

/** More of the same block of code: only the new part is added, so that the block stays scrolled. */
function grow(old: Drawn, now: Block): boolean {
  if (old.code === undefined || !now.code?.startsWith(old.code)) return false;
  if (!now.html.startsWith(old.html.slice(0, -END.length))) return false;
  const inside = old.node.querySelector("code");
  if (!inside) return false;
  const more = document.createElement("span");
  more.textContent = now.code.slice(old.code.length);
  uncover(more);
  inside.append(...more.childNodes);
  codes.set(old.node, now.code);
  return true;
}

/** Milliseconds between two drawings while a text comes. The eye sees it flow, and the processor
 * draws the window ten times in a second and not sixty. */
const PACE = 100;

export class Paper {
  readonly #node: HTMLElement;
  #drawn: Drawn[] = [];
  #text = "";
  /** What is drawn now, and whether as a whole. */
  #seen = "";
  #whole = false;
  #over = false;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** When the next drawing may come: a text that is slow to draw is drawn less often. */
  #next = 0;

  constructor(node: HTMLElement) {
    this.#node = node;
  }

  show(text: string, over: boolean) {
    this.#text = text;
    this.#over = over;
    const wait = over ? 0 : this.#next - performance.now();
    if (over) clearTimeout(this.#timer);
    else if (this.#timer) return;
    this.#timer = undefined;
    if (wait <= 0) this.#draw();
    else
      this.#timer = setTimeout(() => {
        this.#timer = undefined;
        this.#draw();
      }, wait);
  }

  stop() {
    clearTimeout(this.#timer);
  }

  #draw() {
    const began = performance.now();
    const [text, over] = [this.#text, this.#over];
    if (text === this.#seen && (this.#whole || !over)) return;
    const again = over || !text.startsWith(this.#seen);
    const kept = again ? 0 : Math.max(0, this.#drawn.length - 1);
    const start = again ? 0 : (this.#drawn[kept]?.from ?? 0);
    const now = blocks(text.slice(start));
    now.forEach((block, i) => {
      block.from += start;
      block.to += start;
      const old = this.#drawn[kept + i];
      let node = old?.node;
      if (!old || !node || (old.html !== block.html && !grow(old, block))) {
        const made = make(block);
        if (node) node.replaceWith(made);
        else this.#node.append(made);
        node = made;
      }
      if (over) node.normalize();
      this.#drawn[kept + i] = { ...block, node };
    });
    for (const gone of this.#drawn.splice(kept + now.length)) gone.node.remove();
    [this.#seen, this.#whole] = [text, over];
    const end = performance.now();
    this.#next = Math.max(began + PACE, end + Math.min(1000, (end - began) * 5));
  }

  /** The blocks in which something is selected, what of each, and whether all of it. */
  #parts(selected: Range) {
    const contents = (from: [Node, number], to: [Node, number]) => {
      const range = document.createRange();
      range.setStart(...from);
      range.setEnd(...to);
      const text = range.cloneContents();
      // The words of a button are not of the text.
      for (const bar of text.querySelectorAll(".bar")) bar.remove();
      return text;
    };
    const between = (from: [Node, number], to: [Node, number]) => !!contents(from, to).textContent?.trim();
    const start: [Node, number] = [selected.startContainer, selected.startOffset];
    const end: [Node, number] = [selected.endContainer, selected.endOffset];
    return this.#drawn.filter(({ node }) => selected.intersectsNode(node)).map((block) => {
      const { node } = block;
      const [top, bottom]: [Node, number][] = [[node, 0], [node, node.childNodes.length]] as const;
      const [from, to] = [node.contains(start[0]) ? start : top!, node.contains(end[0]) ? end : bottom!];
      // Three clicks also touch the beginning of the next block; that takes nothing of it.
      return { block, taken: contents(from, to), whole: !between(top!, from) && !between(to, bottom!) };
    }).filter((part) => part.taken.textContent?.trim());
  }

  /** What is copied when this is selected: whole blocks as they were written, or `null` for a
   * part of one. */
  source(selected: Range): string | null {
    const parts = this.#parts(selected);
    const [first, last] = [parts[0], parts.at(-1)];
    if (!first || !last || parts.some((part) => !part.whole)) return null;
    return this.#seen.slice(first.block.from, last.block.to).trimEnd();
  }

  /** The same for a quotation, which also takes parts: a part of code is code, a part of anything
   * else is its words. */
  passage(selected: Range): string {
    return this.#parts(selected)
      .map(({ block, taken, whole }) => {
        if (whole) return this.#seen.slice(block.from, block.to).trim();
        if (block.code === undefined) return asWritten(plain(taken).trim(), this.#seen);
        const language = /^language-(.+)$/.exec(block.node.querySelector("code")?.className ?? "")?.[1] ?? "";
        return codeQuoted(asWritten(taken.textContent ?? "", block.code), language);
      })
      .join("\n\n");
  }
}

/** The words of a part of the page, in rows as they are seen. */
function plain(node: Node): string {
  let text = "";
  const apart = () => (text && !text.endsWith("\n") ? "\n" : "");
  for (const one of node.childNodes) {
    if (one instanceof Text) text += one.data.replace(/\s+/g, " ");
    else if (!(one instanceof Element)) continue;
    else if (one.matches("br")) text += "\n";
    else if (one.matches("pre")) text += `${apart()}${one.textContent}\n`;
    else if (one.matches("li")) text += `${apart()}- ${plain(one).trim()}\n`;
    else if (one.matches("td, th")) text += `${text ? " | " : ""}${plain(one).trim()}`;
    else if (one.matches("p, ul, ol, table, thead, tbody, tr, blockquote, h1, h2, h3, h4, h5, h6, div")) text += `${apart()}${plain(one).trim()}\n`;
    else text += plain(one);
  }
  return text;
}
