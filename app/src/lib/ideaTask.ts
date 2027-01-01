// An idea as the beginning of a proposal for a task.

/** The most of a name; the panel of the tasks takes a little more. */
const NAME = 60;

function nameOf(line: string): string {
  if (line.length <= NAME) return line;
  const cut = line.slice(0, NAME + 1);
  const space = cut.lastIndexOf(" ");
  return cut.slice(0, space > NAME / 2 ? space : NAME).trimEnd();
}

/** The text of the idea is the goal, whole, and its first words the name. What a task needs besides is
 * left out: the panel asks the user for it. `form` is the form of a proposal, whose words are taken. */
export function proposalFrom(text: string, form: string): string {
  const lines = form.split("\n");
  const label = (line: string) => line.slice(0, line.indexOf(":") + 1);
  const [first = "", ...more] = text.trim().split("\n");
  const goal = [`${label(lines[2]!)} ${first.trim()}`, ...more.filter((line) => line.trim()).map((line) => `  ${line}`)];
  return [lines[0], `${label(lines[1]!)} ${nameOf(first.trim())}`, ...goal, lines.at(-1)].join("\n");
}
