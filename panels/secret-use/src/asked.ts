// A question for a secret and one for a helper stand in the same row and have the same three answers.
import type { Now, Question } from "./bridge";
import type { HelperQuestion } from "./helperBridge";
import { H, number } from "./helperWords.ts";
import { untilWords, W } from "./words.ts";

export type Asked = {
  number: number;
  title: string;
  until: number;
  /** What its middle is called for a reader of the screen. */
  label: string;
  toTheEnd: string;
  /** What stands on the first answer and on the last. */
  yes: string;
  no: string;
  /** What the last one means, where it is more than a "no". */
  without: string;
  /** What the longer answer means. Empty: it is not offered. */
  untilTheEnd: string;
  secret?: Question;
  helper?: HelperQuestion;
};

const ofSecret = (secret: Question): Asked => ({
  number: secret.number,
  title: secret.title,
  until: secret.until,
  label: W.command,
  toTheEnd: W.toTheEnd,
  yes: secret.server ? W.forServer : W.once,
  no: secret.server ? W.withoutServer : W.no,
  without: secret.server ? W.without : "",
  untilTheEnd: secret.until_the_end ? untilWords(secret.secrets) : "",
  secret,
});
const ofHelper = (helper: HelperQuestion): Asked => ({
  number: helper.number,
  title: H.asksFor(helper.sessionName),
  until: helper.until,
  label: H.itsTask,
  toTheEnd: H.toTheEnd,
  yes: W.once,
  no: W.no,
  without: "",
  untilTheEnd: helper.untilTheEnd ? H.untilTheEnd(helper.model, number(helper.most)) : "",
  helper,
});

/** The one that came first in front. */
export const askedNow = ({ questions, helpers }: Pick<Now, "questions" | "helpers">): Asked[] =>
  [...questions.map(ofSecret), ...helpers.questions.map(ofHelper)].sort((a, b) => a.number - b.number);
