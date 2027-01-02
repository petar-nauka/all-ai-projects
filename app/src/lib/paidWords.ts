// From what a session with another model is paid, in one place for every page: a new session, the field of the limits,
// the accounts and the first lines of a conversation.
import { inBoth } from "desk-words";
import type { Service } from "./otherModels.ts";
import type { Place } from "./modelPlaces.ts";

const W = inBoth(
  {
    here: "Безплатно. Моделът работи на този компютър.",
    own: "Ако платформата е платена, плащаш на нея.",
    account: (service: string) => `Плаща се от сметката ти в ${service}.`,
    leftHere: "Колко остава, пише в „Други модели“.",
    leftThere: "Колко остава, се вижда само там.",
    each: {
      here: "Безплатно е: моделът работи на този компютър.",
      own: "Ако платформата е платена, плащаш на нея за всяко съобщение, също и за заглавието, помощниците и обобщенията, които OpenCode прави сам.",
      account: (service: string) => `Всяко съобщение се плаща от сметката ти в ${service}, също и заглавието, помощниците и обобщенията, които OpenCode прави сам.`,
    },
    row: { here: "безплатно, на този компютър", own: "на платформата, ако е платена", account: (service: string) => `от сметката ти в ${service}` },
  },
  {
    here: "Free. The model runs on this computer.",
    own: "If the service is paid, you pay it.",
    account: (service) => `It is paid from your ${service} account.`,
    leftHere: "“Other models” shows how much is left.",
    leftThere: "You can see how much is left only there.",
    each: {
      here: "It is free: the model runs on this computer.",
      own: "If the service is paid, you pay it for every message, and so for the title, the helpers and the summaries that OpenCode makes by itself.",
      account: (service) => `Every message is paid for from your ${service} account, and so are the title, the helpers and the summaries that OpenCode makes by itself.`,
    },
    row: { here: "free, on this computer", own: "to the service, if it is paid", account: (service) => `from your ${service} account` },
  },
);

type How = "here" | "own" | "account";
/** On this computer, to a platform that he wrote and of which nothing is known, or from his account. */
export const howPaid = (service: Pick<Service, "place">): How => (service.place === "ollama-here" ? "here" : service.place === null ? "own" : "account");
type Of = Pick<Service, "place" | "name">;

const say = (words: { here: string; own: string; account: (service: string) => string }, service: Of) => {
  const how = howPaid(service);
  return how === "account" ? words.account(service.name) : words[how];
};
export const paidFrom = (service: Of) => say(W, service);
/** In the row „Плащане“ of an account. */
export const paidRow = (service: Of) => say(W.row, service);
/** At the beginning of a conversation with OpenCode. */
export const eachPaid = (service: Of) => say(W.each, service);
/** Where the limits of a login would stand: also where he sees what is left, if anything is counted. */
export const paidAndLeft = (service: Of, places: Pick<Place, "id" | "tellsMoney">[]) =>
  howPaid(service) !== "account" ? paidFrom(service) : `${paidFrom(service)} ${places.find((one) => one.id === service.place)?.tellsMoney ? W.leftHere : W.leftThere}`;
