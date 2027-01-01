// What `desk-paste-helper` got, for the trials that paste. It writes every byte into `pasted.txt`,
// then does what a letter says, and writes a line about it.
import { tail, until } from "./wait.mjs";

/** `w` gives the window that is open, `all` is what the trial counts with, `n` the panel. In place of
 * the file another of these can be given: two such programs write into one file. */
export function pasted(w, all, file, n) {
  const written = typeof file === "string" ? tail(file) : file;
  const take = (ok, text) => (ok ? written.took(text) : written.skip());
  const lines = (line) => w().js(`window.lastLines("trial-${n}",500).then(t=>t.split("\\r\\n").filter(l=>l.endsWith(${JSON.stringify(line)})).length)`);
  const type = async (letters) => {
    await w().js(`${w().at(n, "textarea")}.focus()`);
    await w().type(letters);
  };
  return {
    ...written,
    type,
    /** It gets exactly this, or what a pattern says. A piece too many that comes later is seen by the
     * next of these. */
    async gets(what, wanted, also = () => [], expected = []) {
      let text;
      const read = async () => {
        text = written.now();
        return [wanted instanceof RegExp && wanted.test(text) ? `${wanted}` : text, ...(await also())];
      };
      take(await all.check(what, read, [`${wanted}`, ...expected]), text);
    },
    /** It got nothing: a letter that is typed now comes after all that was on its way. */
    async nothing(what, also = () => [], expected = []) {
      const letter = async () => {
        await w().calm();
        await type("z");
        await until("the letter after it", written.now, (text) => text.endsWith("z"));
      };
      take(await all.after(what, letter, async () => [written.now(), ...(await also())], ["z", ...expected]), "z");
    },
    /** A letter that it obeys, and the line that it writes then. */
    async obeys(letter, line) {
      const before = await lines(line);
      letter === "\r" ? await w().key("Enter", "Enter", 13) : await type(letter);
      await until(`the program to get ${JSON.stringify(letter)}`, written.now, (text) => text === letter);
      written.took(letter);
      await until(`the line ${line}`, () => lines(line), (now) => now > before);
    },
  };
}
