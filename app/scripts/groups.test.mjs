// Where a project goes in the row when it is moved among the groups, without a window.
import assert from "node:assert/strict";
import test from "node:test";
import { drop, dropGroup, hiddenIn, moveGroup, orderOf, outOf, partsOf, step } from "../src/lib/groups.ts";

const open = (words) => words.split(" ").map((one) => ({ id: Number(one.match(/\d+/)[0]), group: one.replace(/\d+/, "") }));
const seen = (parts) => parts.map((p) => (p.group ? `${p.group}${p.folded ? "-" : "+"}(${p.shown.map((o) => o.id)})` : p.projects[0].id)).join(" ");
const row = (words, folded = [], front = null) => partsOf(open(words), folded, [front]);

test("with no groups the row is the tabs, one after another", () => {
  assert.equal(seen(row("3 1 2")), "3 1 2");
  assert.deepEqual(orderOf(row("3 1 2")), [3, 1, 2]);
});

test("the projects of a group stand together, where the first of them is", () => {
  const parts = row("1 А2 3 А4 Б5 А6");
  assert.equal(seen(parts), "1 А+(2,4,6) 3 Б+(5)");
  assert.deepEqual(orderOf(parts), [1, 2, 4, 6, 3, 5]);
});

test("a folded group has no tabs but the one in front, and knows whom it hides", () => {
  const parts = row("А1 А2 А3 4", ["А"], 2);
  assert.equal(seen(parts), "А-(2) 4");
  assert.deepEqual(hiddenIn(parts[0]), [1, 3]);
  assert.equal(seen(row("А1 А2 4", ["А", "няма"], 4)), "А-() 4");
});

const steps = (words, id, by, folded = []) => {
  const { tabs, group } = step(row(words, folded, id), id, by);
  return `${tabs} ${group}`;
};

test("a step with the keys: among the tabs as before", () => {
  assert.equal(steps("1 2 3", 2, 1), "1,3,2 ");
  assert.equal(steps("1 2 3", 2, -1), "2,1,3 ");
  assert.equal(steps("1 2 3", 1, -1), "1,2,3 ");
  assert.equal(steps("1 2 3", 3, 1), "1,2,3 ");
});

test("a step with the keys: into an open group, through it and out of it", () => {
  assert.equal(steps("1 А2 А3 4", 1, 1), "1,2,3,4 А");
  assert.equal(steps("А1 А2 А3 4", 1, 1), "2,1,3,4 А");
  assert.equal(steps("А2 А1 А3 4", 1, 1), "2,3,1,4 А");
  assert.equal(steps("А2 А3 А1 4", 1, 1), "2,3,1,4 ");
  assert.equal(steps("А2 А3 1 4", 1, -1), "2,3,1,4 А");
  assert.equal(steps("А1 А2 4", 1, -1), "1,2,4 ");
});

test("a folded group is passed whole, and one alone in its group goes out of it", () => {
  assert.equal(steps("1 А2 А3 4", 1, 1, ["А"]), "2,3,1,4 ");
  assert.equal(steps("А1 А2 4", 2, 1, ["А"]), "1,2,4 ");
  assert.equal(steps("4 А1 5", 1, 1), "4,1,5 ");
});

/** Each name and each tab is 100 wide. */
const boxes = (parts) => {
  let left = 0;
  const box = (what) => ({ ...what, left, right: (left += 100) });
  return parts.flatMap((p) => [...(p.group ? [box({ group: p.group })] : []), ...p.shown.map((o) => box({ id: o.id }))]);
};
const dropped = (words, id, x, folded = []) => {
  const parts = row(words, folded, id);
  const { tabs, group } = drop(parts, boxes(parts), id, x);
  return `${tabs} ${group}`;
};

test("dragged into an open group, among its projects and out of it", () => {
  // [А][1][2][3][4]
  assert.equal(dropped("А1 А2 3 4", 4, 60), "4,1,2,3 А");
  assert.equal(dropped("А1 А2 3 4", 4, 190), "1,4,2,3 А");
  assert.equal(dropped("А1 А2 3 4", 4, 290), "1,2,4,3 А");
  assert.equal(dropped("А1 А2 3 4", 4, 310), "1,2,4,3 ");
  assert.equal(dropped("А1 А2 3 4", 4, 20), "4,1,2,3 ");
  assert.equal(dropped("А1 А2 3 4", 1, 480), "2,3,4,1 ");
});

test("dragged over the name of a folded group it goes in, last; after it, beside it", () => {
  // [А][3][4]
  assert.equal(dropped("А1 А2 3 4", 4, 80, ["А"]), "1,2,4,3 А");
  assert.equal(dropped("А1 А2 3 4", 4, 120, ["А"]), "1,2,4,3 ");
});

test("a project alone in its group: dragged away, the group is gone with it", () => {
  // [А][1][2][3]
  assert.equal(dropped("А1 2 3", 1, 290), "2,1,3 ");
});

test("a whole group is moved among the others", () => {
  const parts = row("1 А2 А3 4 Б5");
  assert.deepEqual(moveGroup(parts, "А", 0), [2, 3, 1, 4, 5]);
  assert.deepEqual(moveGroup(parts, "А", 9), [1, 4, 5, 2, 3]);
  // [1][А][2][3][4][Б][5]
  assert.equal(dropGroup(parts, boxes(parts), "А", 40), 0);
  assert.equal(dropGroup(parts, boxes(parts), "А", 60), 1);
  assert.equal(dropGroup(parts, boxes(parts), "А", 460), 2);
  assert.equal(dropGroup(parts, boxes(parts), "А", 690), 3);
});

test("out of a group by the menu it stands after the group, and one alone in it where it was", () => {
  assert.deepEqual(outOf(row("А1 2 А3 4"), 1), { tabs: [3, 1, 2, 4], group: "" });
  assert.deepEqual(outOf(row("1 А2 3"), 2), { tabs: [1, 2, 3], group: "" });
});

/** The same place and the same group: nothing has changed. */
const shaken = (words, id, folded = []) => {
  const parts = row(words, folded, id);
  const all = boxes(parts);
  const own = all.find((box) => box.id === id);
  const now = { tabs: orderOf(parts), group: parts.find((p) => p.projects.some((o) => o.id === id)).group };
  const moved = [];
  // From one edge of the tab to the other, and 6 points past each: a press there that shook.
  for (let x = own.left - 6; x <= own.right + 6; x += 3) {
    const to = drop(parts, all, id, x) ?? now;
    if (JSON.stringify(to) !== JSON.stringify(now)) moved.push([x - own.left, to]);
  }
  return moved;
};
for (const [what, words, id, folded] of [
  ["the last of an open group", "А1 А2 3", 2],
  ["the last of the last group", "1 А2 А3", 3],
  ["the first of a group", "1 А2 А3 4", 2],
  ["one in the middle of a group", "А1 А2 А3 4", 2],
  ["the only one of its group", "1 А2 3", 2],
  ["the only one of its group, at the end", "1 А2", 2],
  ["the first one after a group", "А1 А2 3 4", 3],
  ["the one between two groups", "А1 А2 3 Б4 Б5", 3],
  ["the first of a group after a group", "А1 А2 Б3 Б4", 3],
  ["the last of a group before a group", "А1 А2 Б3 Б4", 2],
  ["one in front beside its folded group", "1 А2 А3 4", 3, ["А"]],
  ["the first one after a folded group", "1 А2 А3 4", 4, ["А"]],
  ["one with no groups at all", "1 2 3", 2],
])
  test(`over its own tab nothing changes: ${what}`, () => assert.deepEqual(shaken(words, id, folded), []));
