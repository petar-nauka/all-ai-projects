import { about, picture, read } from "./bridge";
import { where } from "./markdown";
import { isDrawing, parentOf } from "./paths";
import { shown } from "./pictures";
import { dress, fromData, named } from "./style";
import { W } from "./words";

// An HTML file is written by an agent or comes from somebody else, and this window holds the
// sessions and the accounts. So three locks stand one behind the other, and what one of them does
// not see another stops:
// 1. what runs, asks or leads away is taken out here, before the page is put in the frame;
// 2. the frame has `sandbox` without `allow-scripts`: nothing in it runs, no form is sent, no
//    window opens. `allow-same-origin` lets this side reach into the frame, for the place where
//    one reads and for the links. NEVER add `allow-scripts` to it: the two together are no lock,
//    and Tauri puts its calls in every frame;
// 3. the frame begins with these rules, and those of the window hold in it too.
export const SANDBOX = "allow-same-origin";
const RULES = "default-src 'none'; img-src blob:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'";
export const EMPTY = `<!doctype html><meta http-equiv="Content-Security-Policy" content="${RULES}">`;

/** A template can hold a part that comes alive in the frame and that nobody here has looked at. */
const OUT = "script,base,meta,link,iframe,frame,object,embed,applet,portal,fencedframe,template,audio,video,source,track";
/** Attributes with an address, or that act. Those that are needed are put back one by one. */
const ADDRESSES = new Set(
  "href src srcset srcdoc action formaction background poster data ping cite longdesc manifest codebase archive classid target download autofocus".split(" "),
);

export interface Drawn {
  page: Document;
  /** Where each link leads, as it was written. In the page itself it leads nowhere. */
  links: Map<Element, string>;
  /** The pictures that were not read yet, each with what puts it in its place. */
  later: Map<Element, () => Promise<void>>;
}

/** Makes of the text of one HTML file what is put in the frame. It keeps the pictures of the
 * page until `forget`, and reads again those that changed on disk. */
export class PageMaker {
  /** By the path in the project, or by the whole address that holds a picture in itself. */
  #kept = new Map<string, { url: string; stamp: string }>();
  #coming = new Map<string, Promise<string>>();
  #over = false;

  constructor(readonly root: number) {}

  async draw(text: string, path: string): Promise<Drawn> {
    const page = new DOMParser().parseFromString(text, "text/html"); // runs and asks nothing
    const own = parentOf(path);
    await this.#fresh();
    const folders = await this.#styles(page, own);
    page.querySelectorAll(OUT).forEach((one) => one.remove());

    const all = [...page.querySelectorAll("*")];
    const urls = new Map<string, string>();
    const key = (link: string, folder: string) => `${folder}\n${link}`;
    const wanted = all.flatMap((one) => {
      const folder = folders.get(one) ?? own;
      const texts = [...one.attributes].map((a) => a.value).filter((value) => /url\(/i.test(value));
      if (one.localName === "style") texts.push(one.textContent ?? "");
      return texts.flatMap(named).map((link) => ({ link, folder }));
    });
    await Promise.all(
      wanted.map(async ({ link, folder }) => {
        const url = await this.#url(link, folder).catch(() => null);
        if (url) urls.set(key(link, folder), url);
      }),
    );

    const drawn: Drawn = { page, links: new Map(), later: new Map() };
    for (const one of all) {
      const folder = folders.get(one) ?? own;
      const give = (link: string) => urls.get(key(link, folder));
      if (one.localName === "style") one.textContent = dress(one.textContent ?? "", give);
      this.#clean(one, give, own, drawn);
    }
    return drawn;
  }

  forget() {
    this.#over = true;
    for (const { url } of this.#kept.values()) URL.revokeObjectURL(url);
    this.#kept.clear();
  }

  /** The styles of the project that the page names, written in the page in their places. Answers
   * with the folder from which each counts its addresses. */
  async #styles(page: Document, own: string) {
    const folders = new Map<Element, string>();
    await Promise.all(
      [...page.querySelectorAll("link")].map(async (link) => {
        const kinds = (link.getAttribute("rel") ?? "").toLowerCase().split(/\s+/);
        const { path } = where(link.getAttribute("href") ?? "", own);
        if (!kinds.includes("stylesheet") || kinds.includes("alternate") || !path || !/\.css$/i.test(path)) return;
        const file = await read(this.root, path).catch(() => null);
        if (file?.as !== "text") return;
        const style = page.createElement("style");
        style.textContent = file.text;
        style.media = link.getAttribute("media") ?? "";
        folders.set(style, parentOf(path));
        link.replaceWith(style);
      }),
    );
    return folders;
  }

  #clean(one: Element, give: (link: string) => string | undefined, own: string, { links, later }: Drawn) {
    const name = one.localName;
    const href = one.getAttribute("href") ?? one.getAttribute("xlink:href");
    const src = one.getAttribute("src");
    for (const { name: whole, localName, value } of [...one.attributes]) {
      const attribute = localName.toLowerCase().replace(/^.*:/, "");
      if (attribute.startsWith("on") || ADDRESSES.has(attribute)) one.removeAttribute(whole);
      else if (/url\(/i.test(value)) one.setAttribute(whole, dress(value, give));
    }
    if (name === "a" || name === "area") {
      if (href === null) return;
      links.set(one, href);
      one.setAttribute("href", "#"); // so that it looks like a link
      if (!one.hasAttribute("title")) one.setAttribute("title", href);
    } else if (name === "img" || name === "input") {
      if (src) this.#place(one, "src", src, own, later);
      if (name === "img" && !one.hasAttribute("alt")) one.setAttribute("alt", W.picture.word);
    } else if (name === "image" && href) {
      this.#place(one, "href", href, own, later);
    } else if (href?.startsWith("#")) {
      one.setAttribute("href", href); // a part of the same drawing
    }
  }

  #place(one: Element, attribute: string, link: string, folder: string, later: Drawn["later"]) {
    const kept = this.#kept.get(this.#name(link, folder) ?? "");
    if (kept) one.setAttribute(attribute, kept.url);
    else
      later.set(one, async () => {
        try {
          const url = await this.#url(link, folder);
          if (url) one.setAttribute(attribute, url);
        } catch (e) {
          one.setAttribute("title", typeof e === "string" ? e : W.picture.unreadable);
        }
      });
  }

  #name(link: string, folder: string) {
    return /^data:/i.test(link) ? link : where(link, folder).path;
  }

  /** `null` for what is no picture of the project. */
  async #url(link: string, folder: string): Promise<string | null> {
    const name = this.#name(link, folder);
    if (!name) return null;
    const kept = this.#kept.get(name);
    if (kept) return kept.url;
    let coming = this.#coming.get(name);
    if (!coming) {
      coming = this.#read(name).finally(() => this.#coming.delete(name));
      this.#coming.set(name, coming);
    }
    return coming;
  }

  async #read(name: string) {
    let [blob, stamp]: [Blob | null, string] = [null, ""];
    if (/^data:/i.test(name)) {
      const data = fromData(name);
      blob = data && drawing(data.bytes, data.svg);
    } else {
      ({ stamp } = await about(this.root, name)); // before the bytes: a change meanwhile is seen
      if (isDrawing(name)) {
        const file = await read(this.root, name);
        blob = file.as === "text" ? drawing(file.text, true) : null;
      } else {
        blob = drawing(await picture(this.root, name), false);
      }
    }
    if (!blob) throw W.picture.unreadable;
    const { src: url } = await shown(blob);
    if (this.#over) URL.revokeObjectURL(url);
    else this.#kept.set(name, { url, stamp });
    return url;
  }

  /** Lets go of the pictures that changed on disk since they were read. */
  async #fresh() {
    await Promise.all(
      [...this.#kept].map(async ([name, { url, stamp }]) => {
        if (!stamp) return;
        const now = await about(this.root, name).catch(() => null);
        if (now?.stamp === stamp) return;
        this.#kept.delete(name);
        URL.revokeObjectURL(url);
      }),
    );
  }
}

/** Without a type the browser goes by the bytes, and never takes them for SVG. As a picture an
 * SVG runs nothing and asks for nothing. */
export const drawing = (what: BlobPart, svg: boolean) => new Blob([what], svg ? { type: "image/svg+xml" } : {});
