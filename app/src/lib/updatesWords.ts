// That Claude Code and Codex do not update themselves here, and what to do about it.
import { inBoth } from "../../../words/both.ts";

export const U = inBoth(
  {
    // Which version is the newest is not known here and is not asked, so it is not said either.
    line: (program: string, version: string | null) => `${program}${version ? ` ${version}` : ""}. Тук не се обновява сам.`,
    tried: (version: string) => `Изпробван е ${version}.`,
    asking: (program: string) => `${program}: пита се за версията…`,
    how: "Как се обновява",
    howOf: (program: string) => `Как се обновява ${program}. Отваря страница в браузъра.`,
  },
  {
    line: (program, version) => `${program}${version ? ` ${version}` : ""}. It does not update itself here.`,
    tried: (version) => `${version} has been tried.`,
    asking: (program) => `${program}: asking for the version…`,
    how: "How to update",
    howOf: (program) => `How to update ${program}. Opens a page in the browser.`,
  },
);
