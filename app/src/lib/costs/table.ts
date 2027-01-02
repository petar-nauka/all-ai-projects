// „Копирай“: the sums as a table with tabs, for a sheet in which one calculates. The first column says what each
// row is, so that a sum is made only of rows of one kind. An empty cell is what is not known.
import { language } from "../../../../words/both.ts";
import type { Known, Line, OfModel, Seen } from "./costs.ts";
import { C } from "./words.ts";

/** How the page calls what it shows. */
export interface Names {
  project: (id: number) => string;
  account: (id: string | null, program: string | null) => string;
  program: (id: string | null) => string;
  platform: (id: string | null) => string;
}

const point = (text: string) => (language() === "bg" ? text.replace(".", ",") : text);
const whole = (n: number | null | undefined) => (n == null ? "" : `${n}`);
const hours = (time: Known) => (time.n === null ? "" : point((time.n / 3_600_000).toFixed(2)));
const dollars = (n: number | null | undefined) => (n == null ? "" : point((n / 1e9).toFixed(4)));
/** A name cannot make a new cell, and a sheet does not read it as a formula. */
const cell = (text: string) => text.replace(/[\t\r\n]+/g, " ").replace(/^(?=[=+\-@])/, " ");

const HEAD = ["row", "project", "account", "program", "platform", "model", "from", "to", "hours", "sessions", "together", "turns", "sent", "whole", "answered", "cached", "money", "most", "unsure"] as const;
type Row = Partial<Record<(typeof HEAD)[number], string>>;

const unsure = (time: boolean, tokens: boolean, money: boolean) =>
  [time && C.unsure.time, tokens && C.unsure.tokens, money && C.unsure.money].filter(Boolean).join("; ");

/** The tokens stand only in the rows of the models, by their kinds: two kinds have no sum of their own. */
const ofLine = (line: Line): Row => ({
  hours: hours(line.time),
  sessions: whole(line.sessions),
  together: hours(line.together),
  turns: whole(line.turns),
  money: dollars(line.money?.n),
  most: line.money?.most ? dollars(line.money.most) : "",
  unsure: unsure(line.time.least || line.time.n === null, !!line.tokens && (line.tokens.least || line.tokens.n === null), !!line.money && (line.money.least || line.money.n === null)),
});
const ofModel = ({ model, sum, least }: OfModel): Row => ({
  model,
  sent: whole(sum.sent),
  whole: whole(sum.whole),
  answered: whole(sum.answered),
  cached: whole(sum.cached),
  money: dollars(sum.cost),
  most: sum.most ? dollars(sum.most) : "",
  unsure: unsure(false, least || !!sum.unknown, sum.cost !== undefined && (least || !!sum.unknown)),
});

export function tableOf(seen: Seen, today: string, names: Names): string {
  const { rows } = C.table;
  const all: Row[] = [];
  const put = (kind: string, row: Row, dated = true) => all.push({ row: kind, ...(dated && { from: seen.from, to: today }), ...row });
  for (const one of seen.projects) {
    const project = names.project(one.project);
    put(rows.project, { project, ...ofLine(one) });
    for (const part of one.parts) {
      const who = { project, account: names.account(part.account, part.program), program: names.program(part.program) };
      put(rows.account, { ...who, ...ofLine(part) });
      for (const model of part.models) put(rows.model, { ...who, platform: names.platform(model.on), ...ofModel(model) });
    }
    for (const model of one.before) put(rows.before, { project, platform: names.platform(model.on), ...ofModel(model) }, false);
  }
  put(rows.all, ofLine(seen.all));
  const head = HEAD.map((name) => (name === "project" ? C.project : C.table[name]));
  return [head, ...all.map((row) => HEAD.map((name) => cell(row[name] ?? "")))].map((row) => row.join("\t")).join("\r\n");
}
