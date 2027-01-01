// What of a session goes on though no turn works and no request waits in it. The one place that says it: the
// questions at closing of the program, of a project and of a tab ask through `room.behind`, and what is new of
// that kind gets its line here.
import type { Now, Wanted } from "../../../panels/secret-use/src/bridge";
import type { Talk } from "./talks";
import { W } from "./words.ts";

const names = (secrets: Wanted[]) => secrets.map(({ name }) => W.behind.name(name)).join(", ");

/** Each in words, that follow „в разговора“; empty when nothing does. */
export const behindOf = (place: string, talk: Talk | undefined, uses: Pick<Now, "questions" | "running" | "helpers">): string[] => [
  // Only Claude Code tells of it.
  ...(talk && "background" in talk && talk.background > 0 ? [W.behind.something] : []),
  ...uses.running.filter((run) => run.session === place).map((run) => W.behind.withKey(names(run.secrets))),
  ...uses.questions.filter((asks) => asks.session === place).map((asks) => W.behind.asksKey(names(asks.secrets))),
  // A task that a session gave to a cheaper model. What was sent is paid for already.
  ...uses.helpers.running.filter((run) => run.session === place).map((run) => W.behind.helper(run.model)),
  ...uses.helpers.waiting.filter((run) => run.session === place).map((run) => W.behind.helperWaits(run.model)),
  ...uses.helpers.questions.filter((asks) => asks.session === place).map((asks) => W.behind.asksHelper(asks.model)),
];
