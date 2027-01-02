// The questions of „Помощ“ in the language of now.
import { language, NAME } from "desk-words";
import bg from "../../../portable/help-bg.txt?raw";
import en from "../../../portable/help-en.txt?raw";
import { questionsFrom } from "../../../portable/help.ts";

const ALL = Object.fromEntries(Object.entries({ bg, en }).map(([name, source]) => [name, questionsFrom(source.replaceAll("{{name}}", NAME))]));
export const questions = () => ALL[language()]!;
