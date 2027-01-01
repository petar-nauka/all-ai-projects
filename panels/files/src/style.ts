// What a style and an address of a page name. Without the page itself, so that it can be tested.

const ADDRESS = /url\(\s*(?:"([^"]*)"|'([^']*)'|([^"'()\s]*))\s*\)/gi;
/** Up to the end of the line that asks, over what stands in quotes. */
const ASKS = /@import(?:"[^"]*"|'[^']*'|[^;"'{}])*(?:;|$)/gi;

/** The addresses of pictures in a style. Those that begin with `#` point inside the page. */
export function named(css: string): string[] {
  const links = [...css.replace(ASKS, "").matchAll(ADDRESS)].map(([, a, b, c]) => a ?? b ?? c ?? "");
  return links.filter((link) => link && !link.startsWith("#"));
}

/** The same style with the addresses that `give` has for its pictures. The others go, and so does
 * every call for another style. What this does not see is stopped by the rules of the frame. */
export function dress(css: string, give: (link: string) => string | null | undefined): string {
  return css.replace(ASKS, "").replace(ADDRESS, (all, a, b, c) => {
    const link = a ?? b ?? c;
    if (link.startsWith("#")) return all;
    const url = give(link);
    return url ? `url("${url}")` : "none";
  });
}

/** A picture that is written in its address. `null` when it is something else, or damaged. */
export function fromData(link: string): { bytes: Uint8Array<ArrayBuffer>; svg: boolean } | null {
  const [, kind, more, body] = /^data:image\/([a-z0-9.+-]+)((?:;[^,;]*)*),(.*)$/is.exec(link) ?? [];
  if (!kind || body === undefined) return null;
  const svg = kind.toLowerCase() === "svg+xml";
  try {
    const plain = decodeURIComponent(body);
    if (!/;base64$/i.test(more!)) return svg ? { bytes: new TextEncoder().encode(plain), svg } : null;
    return { bytes: Uint8Array.from(atob(plain), (letter) => letter.charCodeAt(0)), svg };
  } catch {
    return null;
  }
}
