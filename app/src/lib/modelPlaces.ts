// The places with other models, for the page „Други модели“ and for a new session: what the Rust side says of
// them (src-tauri/src/model_places.rs), and how it is said. Nothing here keeps a key.
import { invoke } from "@tauri-apps/api/core";
import { language } from "desk-words";
import { O } from "./modelPlacesWords.ts";
import type { Listed } from "./accounts";
import type { Client } from "./desk";
import { money } from "./otherModels.ts";

export const CLOUD = "ollama-cloud";
export const HERE = "ollama-here";
/** Where Ollama shows what was spent, by the owner's word. */
export const OLLAMA_COST = "https://ollama.com/settings";
/** One that he adds now. Which `other-<n>` it becomes is said by the answer. */
export const NEW = "other";

export interface Place {
  id: string;
  name: string;
  connected: boolean;
  /** Those through which it works, by their ids: a project has the place when it allows one of them. */
  accounts: string[];
  address: string | null;
  takesKey: boolean;
  tellsMoney: boolean;
  listNeedsKey: boolean;
  keysPage: string | null;
  hosts: string[];
  textPage: string | null;
  keyId: number | null;
  listAt: number | null;
}

export type Price = { kind: "known"; input: number; output: number; inputMost: number; outputMost: number } | { kind: "free" } | { kind: "unknown" };
export interface Model {
  name: string;
  title: string | null;
  context: number | null;
  contextHere: number | null;
  tools: "yes" | "no" | "unknown";
  price: Price;
  otherCharges: boolean;
  storesNothing: boolean;
  fits: "yes" | "noTools" | "shortContext" | "setShort" | "unknown";
}
export interface List {
  at: number;
  models: Model[];
  leftOut: number;
  notOffered: number;
  away: number;
  pricesReadOn: string | null;
}
export interface Chosen {
  place: string;
  model: string;
}
export type Included = { kind: "sum"; left: number; of: number; until: string | null } | { kind: "percent"; left: number; until: string | null };
/** In cents. */
export interface Money {
  at: number;
  included: Included | null;
  bought: number | null;
  limit: number | null;
  limitLeft: number | null;
  used: number | null;
}
/** A word of ours, or the place whose address was typed. */
export type Why = string | { hasItsCard: string };
export interface Fresh {
  list: List | null;
  listTrouble: Why | null;
  money: Money | null;
  moneyTrouble: Why | null;
}
export interface Connected extends Fresh {
  /** Which place it is now. */
  place: string;
  keyId: number | null;
  keyName: string | null;
  sure: boolean;
}

export const modelPlaces = () => invoke<Place[]>("model_places");
/** From the disk. Nobody is asked. */
export const keptModels = (place: string) => invoke<List | null>("kept_models", { place });
/** Asks the place. */
export const refreshPlace = (place: string) => invoke<Fresh>("refresh_place", { place });
export const connectPlace = (place: string, given: { address?: string; name?: string; key?: string; keyId?: number }) => invoke<Connected>("connect_place", { place, ...given });
/** Its choice for a session. It starts nothing. */
export const choosePlaceModel = (id: number, place: string, model: string, client: Client) =>
  invoke<{ listed: Listed }>("choose_place_model", { id, place, model, client });
/** The one that was used last in this project, else anywhere; null when no place is on here. */
export const lastModel = (project: number) => invoke<Chosen | null>("last_model", { project });
/** One that is not in the list; null when that cannot be a name. */
export const modelByName = (place: string, name: string) => invoke<Model | null>("model_by_name", { place, name });
/** What it throws is a sentence for him: which session still works. */
export const removePlace = (place: string) => invoke<unknown>("remove_place", { place });
/** The accounts that the new version let into every project by itself, until he has read that. */
export const placesTurnedOn = (read: boolean) => invoke<string[]>("places_turned_on", { read });

/** The card of a platform that is not there yet. */
export const newPlace = (): Place => ({
  id: NEW, name: "", connected: false, accounts: [], address: null, takesKey: true, tellsMoney: false, listNeedsKey: false, keysPage: null, hosts: [], textPage: null, keyId: null, listAt: null,
});

export const titleOf = (place: Place) => (place.id === CLOUD ? O.cloud : place.id === HERE ? O.here : place.id === NEW ? O.own : place.name);

/** To whom the text goes: said before „Свържи“, and asked nowhere. */
export function goesTo(place: Place): { goes: string; more: string[] } {
  const own = place.id === NEW || place.address !== null;
  const passesOn = place.id === "openrouter" || place.id === "huggingface";
  const goes = own ? O.goesAddress : passesOn ? O.goesOn(place.name) : O.goes(place.name);
  const more = place.id === "openrouter" || place.id === "huggingface" || place.id === "deepinfra" ? [O[place.id]] : [];
  return { goes, more };
}
export function keyHints(place: Place): string[] {
  const hosts = place.hosts.length > 1 ? [O.hosts(inRow(place.hosts))] : [];
  return [...(place.name ? [O.keyHint(place.name)] : []), ...(place.id === "huggingface" ? [O.huggingfaceKey] : []), ...hosts];
}

const letters = (name: string) => name.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
/** The keys of „Тайни“ that are by their name for this place, the newest first: after „Махни“ the key is
 * there, and is shown nowhere to be copied. */
export const keysFor = <T extends { number: number; name: string }>(place: Place, keys: T[]): T[] =>
  place.name ? keys.filter((key) => letters(key.name).includes(letters(place.name))).sort((a, b) => b.number - a.number).slice(0, 3) : [];

/** `now`: he pressed „Свържи“, so what did not go through is not kept. */
export function whyWords(why: Why, place: Place, places: Place[], now: boolean): string {
  const W = O.why, name = place.name || O.own;
  if (typeof why !== "string") return W.hasItsCard(places.filter((one) => one.id === why.hasItsCard).map(titleOf)[0] ?? why.hasItsCard);
  const own = place.id === NEW || place.address !== null;
  switch (why) {
    case "noNet": return own ? W.nobody : now ? W.noNetNow(name) : W.noNet(name);
    case "notFound": return own ? W.notFoundThere : W.notFound(name);
    case "notRunning": return O.silent;
    case "locked": return now ? W.locked : W.lockedLater;
    case "secretsShut": return now ? W.secretsShut : W.secretsShutLater;
    case "late": case "broken": case "wrongKey": case "refused": case "tooMany": case "serviceDown": case "badAnswer": case "tooLong": case "needsKey": return W[why](name);
    case "badKey": case "noKeyHere": case "keyOfAnother": case "noPlace": case "badAddress": case "keyGone": case "dataShut": return W[why];
    default: return W.unknown;
  }
}

/** „a, b и c“ */
export const inRow = (names: string[]) => (names.length > 1 ? O.and(names.slice(0, -1).join(", "), names.at(-1)!) : names.join());

/** A mark for the trials: a word, and no sentence. */
export const codeOf = (why: Why | null | undefined) => (!why ? undefined : typeof why === "string" ? why : "hasItsCard");

const SHUT = ["locked", "secretsShut"];
const OF_KEY = ["wrongKey", "refused", "keyGone", ...SHUT];
/** The trouble is with the key, and not with the place. */
export const isOfKey = (why: Why | null | undefined): why is string => typeof why === "string" && OF_KEY.includes(why);
/** The key is good and cannot be taken out now: „Тайни“ is locked or did not open. */
export const isShut = (why: Why | null | undefined) => typeof why === "string" && SHUT.includes(why);
/** What a question did not bring, each thing once. `list`: the one that is shown. */
export function troublesOf(fresh: Fresh, place: Place, places: Place[], list: List | null, now: number): string[] {
  const { listTrouble, moneyTrouble } = fresh;
  const key = [moneyTrouble, listTrouble].find(isOfKey);
  if (key) return [whyWords(key, place, places, false)];
  const says: string[] = [];
  if (listTrouble) {
    const noList = place.address !== null && (listTrouble === "notFound" || listTrouble === "badAnswer");
    if (list) says.push(O.newListNotRead(listDay(list.at, now)));
    else if (noList) says.push(O.noListThere);
    says.push(...(noList ? [] : [whyWords(listTrouble, place, places, false)]));
  }
  if (moneyTrouble) says.push(O.notSaid(place.name));
  return says;
}

const where = () => (language() === "bg" ? "bg" : "en-GB");
const hour = (at: number | Date) => new Date(at).toLocaleTimeString(where(), { hour: "2-digit", minute: "2-digit" });
/** „днес, 11:20“, „31 декември, 11:20“ */
export function listDay(at: number, now: number): string {
  if (new Date(at).toDateString() === new Date(now).toDateString()) return O.today(hour(at));
  return `${dayOf(new Date(at), now)}, ${hour(at)}`;
}
function dayOf(day: Date, now: number): string {
  const year = day.getFullYear() === new Date(now).getFullYear() ? undefined : ("numeric" as const);
  const parts = new Intl.DateTimeFormat(where(), { day: "numeric", month: "long", year }).formatToParts(day);
  // In Bulgarian a short word with a point stands after the year, and a sentence can end there.
  return (parts.at(-1)?.type === "literal" ? parts.slice(0, -1) : parts).map((part) => part.value).join("");
}
/** „15 януари“, and for what ends today also the hour. */
function untilDay(until: string | null, now: number): string | null {
  const at = new Date(until ?? "");
  if (Number.isNaN(at.getTime())) return null;
  return at.toDateString() === new Date(now).toDateString() ? O.today(hour(at)) : dayOf(at, now);
}

/** What is left: lines with a sum, or a sentence. Only what the service said. */
export function moneyLines(place: Place, said: Money, now: number): { what: string; sum?: string }[] {
  const sum = (cents: number) => money(cents * 10);
  const lines: { what: string; sum?: string }[] = [];
  if (said.included) {
    const { included } = said, day = untilDay(included.until, now);
    const left = included.kind === "sum" ? sum(included.left) : `${included.left}%`;
    if (included.left <= 0) lines.push({ what: day ? O.renews(day) : O.usedUp });
    else lines.push({ what: O.included, sum: day ? O.until(left, day) : left });
  }
  if (said.bought !== null) lines.push({ what: O.bought, sum: said.bought > 0 ? sum(said.bought) : said.bought === 0 ? O.noneBought : sum(said.bought) });
  if (place.id === "openrouter") lines.push(said.limitLeft !== null ? { what: O.limit, sum: sum(said.limitLeft) } : { what: O.noLimit(place.name) });
  return lines;
}

export function priceWords(model: Model, place: Place): string {
  const { price } = model;
  if (price.kind === "unknown") return O.unknown;
  if (price.kind === "free") return place.id === HERE ? O.freeHere : O.free(place.name);
  const of = (least: number, most: number) => (least === most ? money(least) : `${money(least)} – ${money(most)}`);
  const words = `${of(price.input, price.inputMost)} / ${of(price.output, price.outputMost)}`;
  return model.otherCharges ? `${words} ${O.more}` : words;
}
const isSpan = ({ price }: Model) => price.kind === "known" && (price.input !== price.inputMost || price.output !== price.outputMost);

/** Once, under the list. */
export function underList(list: List, place: Place): string[] {
  const says: string[] = [];
  if (list.models.some(({ price }) => price.kind === "known")) says.push(O.perMillion);
  if (list.pricesReadOn) says.push(O.readOn(place.name, dayOf(new Date(`${list.pricesReadOn}T12:00`), 0)));
  if (list.models.some(isSpan)) {
    if (place.id === CLOUD) says.push(O.spanHours);
    if (place.id === "huggingface") says.push(O.spanHuggingface);
  }
  if (list.notOffered) says.push(O.notOffered(list.notOffered));
  if (list.leftOut) says.push(O.leftOut(list.leftOut));
  return says;
}

/** Why it is not for a session, or what has to be known before. `bad`: it cannot be chosen. */
export function fitWords(model: Model, place: Place): { says: string; kind: "good" | "wait" | "bad" } | null {
  const here = place.id === HERE;
  switch (model.fits) {
    case "noTools": return { says: O.noTools, kind: "bad" };
    case "shortContext": return { says: O.short(model.context ?? 0), kind: "bad" };
    case "setShort": return { says: O.setShort(model.contextHere ?? 0), kind: "bad" };
    case "yes": return here ? { says: O.fits, kind: "good" } : null;
    // Of a service nothing is said that the service did not say. Here he can look.
    case "unknown": return here ? { says: O.notKnown, kind: "wait" } : null;
  }
}
/** Whether a project has the place. This computer is there before it has an account. */
export const isOnIn = (place: Place, allowed: string[]) =>
  place.connected && (place.accounts.length ? place.accounts.some((one) => allowed.includes(one)) : place.id === HERE);
/** It can be chosen for a session. */
export const canWork = (model: Model) => model.fits === "yes" || model.fits === "unknown";

/** The same as a mark for the trials. */
export const CAN = { yes: "yes", noTools: "no-tools", shortContext: "short-context", setShort: "length-set-short", unknown: "length-unknown" } as const;
const ORDER = ["yes", "unknown", "setShort", "shortContext", "noTools"];
export const byFit = (models: Model[]) => models.toSorted((a, b) => ORDER.indexOf(a.fits) - ORDER.indexOf(b.fits));

export const found = (models: Model[], words: string) => {
  const all = words.toLowerCase().split(/\s+/).filter(Boolean);
  return models.filter((one) => all.every((word) => `${one.name} ${one.title ?? ""}`.toLowerCase().includes(word)));
};
