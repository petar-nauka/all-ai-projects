// What a client may take as something of its own in a text that is pasted into it, and the
// signs in it that are not seen. Only finds them: nothing in the text is changed. The words
// for each kind are in words.ts; where each rule comes from is in the README.

export type Kind =
  | "command"
  | "shell"
  | "skill"
  | "lineSkill"
  | "line"
  | "file"
  | "inside"
  | "effort"
  | "agents"
  | "cloud"
  | "picture"
  | "codexSkill"
  | "codexLink"
  | "codexList"
  | "other";
/** `known`: the client's own documentation or source says so. Otherwise it is only possible. */
export type Mark = { kind: Kind; known: boolean; text: string; line: number };
/** A part of the text: `mark` is its number in the list, `sign` the names of signs not seen. */
export type Piece = { text: string; mark: number | null; sign: string | null };
export type Looked = { marks: Mark[]; signs: number; pieces: Piece[] };

type Rule = [Kind, boolean, RegExp];
const PICTURE = /[^\s„“”«»"'()<>]+\.(?:png|jpe?g|gif|webp)(?![\p{L}\p{N}])/giu;

/** Those that come first win where two meet. */
const CLAUDE: Rule[] = [
  ["command", true, /^\/\S+/gu],
  ["shell", true, /^!.*/gu],
  ["cloud", false, /^&\s*\S*/gu],
  ["skill", true, /(?<=\s)\/[\p{L}\p{N}_][\p{L}\p{N}_:-]*(?!\S)/gu],
  ["line", false, /(?<=\n)(?:\/\S+|!.+)/gu],
  ["file", true, /(?<![\p{L}\p{N}_@/.+-])@(?:"[^"\n]+"|\S*[^\s.,;:!?)\]}»“”"'])/gu],
  ["inside", false, /[^\s@„“”"'(]+@\S*[^\s.,;:!?)\]}»“”"']/gu],
  ["effort", true, /\bultrathink\b/giu],
  ["agents", false, /\bultracode\b/giu],
  ["picture", false, PICTURE],
];

const CODEX: Rule[] = [
  ["command", true, /^\/[^\s/]+(?!\S)/gu],
  ["shell", true, /^!.*/gu],
  ["codexLink", true, /\[[$@][^\]\n]+\]\([^)\n]+\)/gu],
  // These names are of variables, and Codex passes them over.
  [
    "codexSkill",
    true,
    /\$(?!(?:PATH|HOME|USER|SHELL|PWD|TMPDIR|TEMP|TMP|LANG|TERM|XDG_CONFIG_HOME)(?![\w:-]))(?=[\d_:-]*[a-z])[\w:-]+/gi,
  ],
  ["codexList", true, /(?<!\S)@\S+$/gu],
  ["picture", false, /^[^\n]+\.(?:png|jpe?g|gif|webp)$/giu],
];
/** A longer text that begins with `!` is words for Codex. */
const LONGEST_SHELL = 1000;

const BOTH = [...CLAUDE, ...CODEX].map(([, , rule]): Rule => ["other", false, rule]);

function rules(program: string, length: number): Rule[] {
  if (program === "Claude Code") return CLAUDE;
  if (program === "Codex") return length > LONGEST_SHELL ? CODEX.filter(([kind]) => kind !== "shell") : CODEX;
  return BOTH;
}

/** Signs without a picture and signs that turn the direction of the letters. The two that
 * belong to a picture before them are left: they hide nothing. */
const SIGNS =
  /(?:(?<!\p{Emoji})[\ufe0e\ufe0f]|(?<![\p{Emoji}\ufe0f])\u200d|\u200d(?!\p{Extended_Pictographic})|\r(?!\n)|(?![\n\r\t\ufe0e\ufe0f\u200d])[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}\u2800])+/gu;
const nameOf = (sign: string) => `U+${sign.codePointAt(0)!.toString(16).toUpperCase().padStart(4, "0")}`;

export function look(text: string, program: string): Looked {
  const hidden = [...text.matchAll(SIGNS)].map((m) => ({ from: m.index, to: m.index + m[0].length, all: [...m[0]] }));
  // A client or a paste may leave such signs out, and what they broke is then one word.
  let clean = "";
  const at: number[] = [];
  let from = 0;
  for (const next of [...hidden, { from: text.length, to: text.length }]) {
    clean += text.slice(from, next.from);
    for (; from < next.from; from++) at.push(from);
    from = next.to;
  }

  const taken = new Uint8Array(text.length);
  const found: { from: number; to: number; kind: Kind; known: boolean }[] = [];
  for (const [kind, known, rule] of rules(program, [...clean].length))
    for (const m of clean.matchAll(rule)) {
      const [start, end] = [at[m.index]!, at[m.index + m[0].length - 1]! + 1];
      if (taken.subarray(start, end).includes(1)) continue;
      taken.fill(1, start, end);
      const first = kind === "skill" && clean[m.index - 1] === "\n";
      found.push({ from: start, to: end, kind: first ? "lineSkill" : kind, known });
    }
  found.sort((a, b) => a.from - b.from);

  let line = 1;
  let counted = 0;
  const marks = found.map(({ from, to, kind, known }) => {
    line += text.slice(counted, from).split("\n").length - 1;
    counted = from;
    return { kind, known, text: text.slice(from, to).replace(SIGNS, ""), line };
  });

  const edges = [...new Set([0, text.length, ...[...found, ...hidden].flatMap((one) => [one.from, one.to])])].sort((a, b) => a - b);
  const pieces: Piece[] = [];
  let [m, h] = [0, 0];
  for (let i = 0; i + 1 < edges.length; i++) {
    const [start, end] = [edges[i]!, edges[i + 1]!];
    while (found[m] && found[m]!.to <= start) m++;
    while (hidden[h] && hidden[h]!.to <= start) h++;
    pieces.push({
      text: text.slice(start, end),
      mark: found[m] && found[m]!.from <= start ? m : null,
      sign: hidden[h] && hidden[h]!.from <= start ? `⟨${hidden[h]!.all.map(nameOf).join(" ")}⟩` : null,
    });
  }
  return { marks, signs: hidden.reduce((n, one) => n + one.all.length, 0), pieces };
}
