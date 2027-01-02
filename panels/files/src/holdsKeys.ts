// Which files hold keys by custom, known by their names alone: a key that stands in another file is not seen
// by this. The list is that of crates/desk-keys-in-files, and the rules are those of its src/lib.rs;
// samples.json there holds the two to the same answers.
import names from "../../../crates/desk-keys-in-files/names.json" with { type: "json" };

export type Kind = "env" | "login" | "surely" | "perhaps";

const pattern = (what: string) => new RegExp(`^${what.replace(/[.+?^${}()|[\]\\]/g, "\\$&").replaceAll("*", "[^]*")}$`);
const named = (all: string[]) => {
  const patterns = all.filter((one) => !one.includes("/")).map(pattern);
  return (name: string) => patterns.some((one) => one.test(name));
};
/** A folder, and all behind it. */
const placed = (all: string[]) => {
  const places = all.filter((one) => one.includes("/")).map((one) => [one.slice(0, one.indexOf("/")), pattern(one.slice(one.indexOf("/") + 1))] as const);
  return (parts: string[]) => places.some(([folder, rest]) => parts.some((part, at) => part === folder && at + 1 < parts.length && rest.test(parts.slice(at + 1).join("/"))));
};
const is = { env: named(names.env), free: named(names.free), login: named(names.logins), surely: named(names.surely), open: named(names.open), perhaps: named(names.perhaps) };
const lies = { surely: placed(names.surely), perhaps: placed(names.perhaps) };

const partsOf = (path: string) => path.replaceAll("\\", "/").toLowerCase().split("/").map((part) => part.split(":")[0]!.replace(/[. ]+$/, ""));
const isEnv = (name: string) => name.startsWith("env~") || (is.env(name) && !is.free(name));

/** `.env` and its kin, also what lies in a folder with such a name, whatever else it is. */
export const inEnv = (path: string) => partsOf(path).some(isEnv);

/** `path` is in the folder of the project. */
export function kindOf(path: string): Kind | null {
  const parts = partsOf(path);
  const last = parts.at(-1)!;
  if (parts.some(is.login)) return "login";
  if (parts.some(isEnv)) return "env";
  if ((is.surely(last) || lies.surely(parts)) && !is.open(last)) return "surely";
  return parts.some((name) => is.surely(name) || is.perhaps(name)) || lies.surely(parts) || lies.perhaps(parts) ? "perhaps" : null;
}

/** Also one that only perhaps does: it is said before the press, and nothing is refused. */
export const holdsKeys = (path: string) => kindOf(path) !== null;
