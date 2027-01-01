// What the page looks at before a picture goes into a message.
import { language } from "desk-words";
import { visible } from "./visible";
import { W } from "./words";

export const MOST = 5;
export const MOST_BYTES = 8 * 1024 * 1024;

/** The kind by the first bytes: a name or the word of another program can say something else. */
export function kindOf(bytes: Uint8Array<ArrayBuffer>) {
  const begins = (head: number[], at = 0) => head.every((byte, n) => bytes[at + n] === byte);
  if (begins([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])) return "image/png";
  if (begins([0xff, 0xd8, 0xff])) return "image/jpeg";
  if (begins([0x47, 0x49, 0x46, 0x38]) && (bytes[4] === 0x37 || bytes[4] === 0x39) && bytes[5] === 0x61) return "image/gif";
  if (begins([0x52, 0x49, 0x46, 0x46]) && begins([0x57, 0x45, 0x42, 0x50], 8)) return "image/webp";
  return null;
}

export type Why = "kind" | "size" | "unread" | "broken";
const WHY: readonly string[] = ["kind", "size", "unread", "broken"] satisfies Why[];
/** Whether this is one of the reasons above, and not words of the bridge. */
export const isWhy = (why: unknown): why is Why => typeof why === "string" && WHY.includes(why);
export const refusal = (name: string, why: Why) => W.picture[isWhy(why) ? why : "unread"](visible(name));
export const tooMany = (left: number) => W.picture.tooMany(MOST, left);

/** „240 KB“, „3,2 MB“; in English with a point. */
export function sizeOf(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  const mega = bytes / 1024 / 1024;
  return mega < 1 ? `${Math.round(bytes / 1024)} KB` : `${language() === "bg" ? mega.toFixed(1).replace(".", ",") : mega.toFixed(1)} MB`;
}
