// What a reader of the screen is told, after a move and when there is nowhere to go. In both languages.
import { inBoth } from "../../../words/both.ts";

export const W = inBoth(
  {
    place: (name: string, place: number, all: number) => `„${name}“: място ${place} от ${all}`,
    stays: (name: string, place: number, all: number) => `„${name}“ остава на място ${place} от ${all}`,
  },
  {
    place: (name, place, all) => `“${name}”: place ${place} of ${all}`,
    stays: (name, place, all) => `“${name}” stays at place ${place} of ${all}`,
  },
);
