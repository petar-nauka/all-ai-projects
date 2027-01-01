// The commands for independent opinions (bridge/src/lib.rs), with their forms (crates/desk-table/src/opinions.rs).
// No word of an answer comes from here before the last of those that were asked has ended.
import { invoke } from "@tauri-apps/api/core";

export type Why = "notSent" | "notAsked" | "limit" | "stopped" | "fault" | "lost" | "left";
/** Who is to be asked, or to compare. A model has the name of its service. */
export type Model = { name: string; program: string; account: string; maker: string | null };
/** The most that a text costs with a model, in words, with what else he should know of it; or why it cannot go. */
export type Price = { most: string; more?: string } | { no: string };
export type Who = { session: number } | { model: Model };
export type Row = { id: number; title: string; asked: number; over: number; open: boolean };
export type Asked = {
  name: string;
  program: string;
  account: string;
  maker: string | null;
  session: number | null;
  state: "waits" | "goes" | "asked" | "answered" | "ended";
  turn: string | null;
  why: Why | null;
};
export type Opinion = { letter: string; text: string; covered: number; recommends: string | null; risk: string | null; cut: boolean; who: number | null };
/** `of`: its place among the opinions. `null`: there is no opinion with this letter. */
export type Quote = { of: number | null; words: string; found: boolean };
export type Line = { about: number[]; text: string; quotes: Quote[] };
/** `mark`: which one it is, for all that is written down of it. */
export type Comparison = { mark: string; by: Asked; text: string | null; cut: boolean; parts: [Line[], Line[], Line[], Line[]] | null };
export type Opinions = {
  id: number;
  project: number;
  question: string;
  since: number;
  asked: Asked[];
  opinions: Opinion[] | null;
  named: boolean;
  uncovered: string[];
  comparison: Comparison | null;
  /** He has chosen. `chosen`: the letter, or `null` for neither. */
  decided: boolean;
  chosen: number | null;
  file: string | null;
};

const ask = <T>(name: string, what: Record<string, unknown>) => invoke<T>(`plugin:desk-table|${name}`, what);

/** Those of a project, the newest first, and how many on the disk could not be opened. */
export const listOf = (project: number) => ask<[Row[], number]>("opinions", { project });
export const textOf = (question: string) => ask<string>("opinions_text", { question });
export const namesIn = (project: number, question: string, whom: Who[]) => ask<string[]>("names_in_question", { project, question, whom });
export const beginOpinions = (project: number, question: string, whom: Who[]) => ask<Opinions>("begin_opinions", { project, question, whom });

/** What can be done with one question. */
export const of = (id: number) => ({
  look: () => ask<Opinions>("look_at_opinions", { id }),
  /** The text, to be sent now, once. */
  ask: (seat: number) => ask<string>("ask_for_opinion", { id, seat }),
  given: (seat: number, turn: string | null) => ask<Opinions>("opinion_given", { id, seat, turn }),
  answered: (seat: number, text: string, cut: boolean) => ask<Opinions>("opinion_answered", { id, seat, text, cut }),
  ended: (seat: number, why: Why) => ask<Opinions>("opinion_ended", { id, seat, why }),
  comparisonText: (by: Who) => ask<string>("comparison_text", { id, by }),
  compare: (by: Who, mark: string) => ask<string>("ask_to_compare", { id, by, mark }),
  comparisonGiven: (mark: string, turn: string | null) => ask<Opinions>("comparison_given", { id, mark, turn }),
  compared: (mark: string, text: string, cut: boolean) => ask<Opinions>("compared", { id, mark, text, cut }),
  comparisonEnded: (mark: string, why: Why) => ask<Opinions>("comparison_ended", { id, mark, why }),
  showNames: () => ask<Opinions>("show_names", { id }),
  choose: (letter: number | null) => ask<Opinions>("choose_opinion", { id, letter }),
  write: () => ask<Opinions>("write_opinions", { id }),
  forget: () => ask<void>("forget_opinions", { id }),
});

/** Whose the models of Ollama are, by how their names begin: the same names as in crates/desk-table/src/cover.rs. */
const MAKERS = { mimo: "Xiaomi", "gpt-oss": "OpenAI", glm: "Z.ai", minimax: "MiniMax", nemotron: "NVIDIA", kimi: "Moonshot AI", deepseek: "DeepSeek", qwen: "Alibaba" };
export const modelOf = (name: string): Model => ({ name, program: "Ollama", account: "", maker: Object.entries(MAKERS).find(([begins]) => name.startsWith(begins))?.[1] ?? null });

/** Signs that nobody sees in a text, or that turn it round: the ones of crates/desk-secret-use/src/command.rs, without
 * the spaces of other widths and what stands inside a picture sign, for in an answer these are usual. */
export const hasUnseen = (text: string) =>
  /[\0-\x08\v\f\x0e-\x1f\x7f-\x9f\xad\u034f\u0600-\u0605\u061c\u06dd\u070f\u115f\u1160\u17b4\u17b5\u180b-\u180f\u200b-\u200f\u2028-\u202e\u2060-\u206f\u2800\u3164\ue000-\uf8ff\ufe00-\ufe0f\ufeff\uffa0\ufff0-\ufffb\u{e0000}-\u{10ffff}]/u.test(
    text.replace(/[\p{Extended_Pictographic}\d#*]\p{Emoji_Modifier}?\ufe0f?\u20e3?(?:\u200d\p{Extended_Pictographic}\p{Emoji_Modifier}?\ufe0f?)*/gu, ""),
  );

/** What is known of the most that each model costs, for one text. */
export type Prices = { of: string; all: Record<string, Price> };
/** Which of the ticked models get this question, and whether something of them is still not known. What he has not seen
 * the most of does not go out. `there`: those that can be asked; nothing until it is known. */
export function asksOf(ticked: string[], there: string[] | undefined, prices: Prices, question: string) {
  const mine = there ? ticked.filter((name) => there.includes(name)) : [];
  const price = (name: string) => (prices.of === question ? prices.all[name] : undefined);
  return { price, asks: mine.filter((name) => { const one = price(name); return !!one && "most" in one; }), waits: there ? mine.some((name) => !price(name)) : ticked.length > 0 };
}
export type OfOne = ReturnType<typeof of>;
