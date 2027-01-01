import { explain, picture } from "./bridge";
import { where } from "./markdown";
import { W } from "./words";

/** Points of colour: 60 million take about 240 MB in memory, however small the file is. */
const MOST = 60_000_000;

/** The picture that these bytes hold, or words on why it is not shown. Who asks lets go of its
 * address, `image.src`, when it is not needed any more. */
export async function shown(bytes: Blob): Promise<HTMLImageElement> {
  const url = URL.createObjectURL(bytes);
  try {
    const image = new Image();
    await new Promise((read, no) => {
      image.onload = read;
      image.onerror = () => no(W.picture.unreadable);
      image.src = url;
    });
    const { naturalWidth: wide, naturalHeight: high } = image;
    if (wide * high > MOST) throw W.picture.large(wide, high);
    return image;
  } catch (e) {
    URL.revokeObjectURL(url);
    throw e;
  }
}

/** The pictures of the project in one text of the preview. Each is read when it comes near the
 * part that is on the screen, and kept until `forget`, so that typing does not read it again. */
export class Pictures {
  #shown = new Map<string, HTMLImageElement>();
  #coming = new Map<string, Promise<HTMLImageElement>>();
  #urls: string[] = [];
  #near: IntersectionObserver | null = null;
  #over = false;

  constructor(readonly root: number) {}

  /** After the page was drawn anew. A picture that is no file of the project stays as its words. */
  place(page: HTMLElement, folder: string) {
    this.#near?.disconnect();
    if (this.#over) return;
    const paths = new Map<Element, string>();
    const near = new IntersectionObserver(
      (seen) => {
        for (const { target, isIntersecting } of seen) {
          if (!isIntersecting) continue;
          near.unobserve(target);
          void this.#show(target, paths.get(target)!);
        }
      },
      { root: page, rootMargin: "800px" },
    );
    this.#near = near;
    for (const place of page.querySelectorAll<HTMLElement>("[data-picture]")) {
      const { path } = where(place.dataset.picture!, folder);
      const known = path && this.#shown.get(path);
      if (known) this.#put(place, known);
      else if (path) {
        paths.set(place, path);
        near.observe(place);
      }
    }
  }

  forget() {
    this.#over = true;
    this.#near?.disconnect();
    this.#urls.forEach((url) => URL.revokeObjectURL(url));
  }

  async #show(place: Element, path: string) {
    try {
      let coming = this.#coming.get(path);
      if (!coming) this.#coming.set(path, (coming = this.#read(path)));
      const image = await coming;
      this.#shown.set(path, image);
      this.#put(place, image);
    } catch (e) {
      place.textContent += `. ${typeof e === "string" ? e : explain(e)}`;
    } finally {
      this.#coming.delete(path);
    }
  }

  #put(place: Element, image: HTMLImageElement) {
    const here = image.isConnected ? (image.cloneNode() as HTMLImageElement) : image;
    here.alt = place.textContent ?? "";
    place.replaceChildren(here);
  }

  async #read(path: string) {
    // Without a type the browser goes by the bytes, and never takes them for SVG.
    const image = await shown(new Blob([await picture(this.root, path)]));
    if (this.#over) URL.revokeObjectURL(image.src);
    else this.#urls.push(image.src);
    return image;
  }
}
