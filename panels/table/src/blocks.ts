// A part of a table as pieces that are new or not, for the marks beside what was added. A piece
// ends only at an empty line outside a block of code, so each is Markdown that stands by itself.

export type Piece = { text: string; added: boolean };

export function pieces(text: string, added: [number, number][]): Piece[] {
  const lines = text.split("\n");
  const isNew = (from: number, to: number) => added.some(([a, b]) => a < to && b > from && lines.slice(Math.max(a, from), Math.min(b, to)).some((line) => line.trim()));
  const all: Piece[] = [];
  const put = (from: number, to: number) => {
    const piece = { text: lines.slice(from, to).join("\n"), added: isNew(from, to) };
    const last = all.at(-1);
    // Empty lines stay with what is before them.
    if (last && (last.added === piece.added || !piece.text.trim())) last.text += `\n${piece.text}`;
    else all.push(piece);
  };
  let fence = "";
  let from = 0;
  lines.forEach((line, n) => {
    const mark = /^ {0,3}(`{3,}|~{3,})/.exec(line)?.[1] ?? "";
    if (!fence) fence = mark;
    else if (mark.startsWith(fence) && !line.trim().slice(mark.length)) fence = "";
    if (line.trim() || fence || n === lines.length - 1) return;
    put(from, n + 1);
    from = n + 1;
  });
  put(from, lines.length);
  return all;
}
