// What is typed and not sent is on the page and on the disk after the program was closed: whoever
// opens the conversation, however often, and whatever comes before the first word of its bridge. The
// bridge is made up, and its words come when the test lets them.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { open } from "./page.mjs";

let w;
before(async () => (w = await open({ line: true })));
after(() => w?.close());

const LINE = ".write textarea";
const KEPT = "недописан ред";
/** So long that the page would have given its line by itself. */
const LATER = 1_300;
const pause = (ms) => new Promise((r) => setTimeout(r, ms));
/** `each`: the bridge gives every panel what is on the disk, and not only the first one. */
const begin = (text = KEPT, each = false, late = false) => w.js(`kept.begin(${JSON.stringify(text)},${each},${late})`);
/** All in one go: no word of the bridge can come between. */
const all = (...what) => w.js(`{${what.map((one) => `kept.${one};`).join("")}}`);
/** What is in the field, and what is on the disk. */
const stands = () => w.js(`[document.querySelector("${LINE}")?.value ?? null, kept.disk()]`);
const type = async (text) => {
  await w.click(LINE);
  await w.insert(text);
};
/** Empties the field as a person does it. */
async function empty() {
  await w.click(LINE);
  await w.js(`document.querySelector("${LINE}").select()`);
  await w.key("Backspace", { number: 8 });
  await w.until(`document.querySelector("${LINE}").value === ""`);
}

for (const each of [false, true]) {
  const how = each ? "given to every panel" : "given once";
  const starts = (text) => begin(text, each);

  test(`${how}: a panel that opens, leaves and opens again before the first word has the line`, async () => {
    await starts();
    await all("show(true)", "show(false)", "show(true)", "word(1)", "word(2)");
    assert.deepEqual(await stands(), [KEPT, KEPT]);
    await pause(LATER);
    assert.deepEqual(await stands(), [KEPT, KEPT]);
  });

  test(`${how}: a panel that left before the first word leaves the line to one that comes much later`, async () => {
    await starts();
    await all("show(true)", "show(false)", "word(1)");
    await pause(LATER);
    await all("show(true)", "word(2)");
    await pause(LATER);
    assert.deepEqual(await stands(), [KEPT, KEPT]);
  });

  // A long conversation comes to the page by another way than a short one, and can come after it.
  test(`${how}: the word to the second panel comes long before the word to the first`, async () => {
    await starts();
    await all("show(true)", "show(false)", "show(true)", "word(2)");
    await pause(LATER);
    assert.equal((await stands())[1], KEPT, "not taken off the disk meanwhile");
    await all("word(1)");
    await pause(LATER);
    assert.deepEqual(await stands(), [KEPT, KEPT]);
  });

  test(`${how}: a conversation that is closed before the first word keeps its line`, async () => {
    await starts();
    await all("show(true)");
    await w.js("kept.close()");
    assert.equal((await stands())[1], KEPT);
    await all("show(false)", "show(true)", "word(2)");
    await pause(LATER);
    assert.deepEqual(await stands(), [KEPT, KEPT]);
  });

  test(`${how}: what the window puts in before the first word stands below the line`, async () => {
    await starts();
    await all("show(true)");
    await w.js(`void (window.was = kept.put("откъс"))`);
    await pause(100);
    await all("word(1)");
    assert.equal(await w.js("was"), "put");
    await pause(LATER);
    assert.deepEqual(await stands(), [`${KEPT}\nоткъс`, `${KEPT}\nоткъс`]);
  });

  test(`${how}: a file that the window names before the first word stands in the line`, async () => {
    await starts();
    await all("show(true)", "show(false)");
    await w.js(`void (window.was = kept.name("ноти.md"))`);
    await pause(100);
    await all("word(1)");
    assert.equal(await w.js("was"), "put");
    await all("show(true)", "word(2)");
    await pause(LATER);
    const [field, disk] = await stands();
    assert.match(field, /^недописан ред @ноти\.md/);
    assert.equal(disk, field);
  });

  test(`${how}: the line comes below what is typed meanwhile, once, and the typing goes on where it was`, async () => {
    await starts();
    await all("show(true)", "show(false)", "show(true)");
    await type("друго");
    await all("word(1)", "word(2)");
    assert.equal((await stands())[0], `друго\n${KEPT}`);
    await w.insert(" нещо");
    await pause(LATER);
    assert.deepEqual(await stands(), [`друго нещо\n${KEPT}`, `друго нещо\n${KEPT}`]);
    await empty();
    await all("show(false)", "show(true)", "word(3)");
    await pause(LATER);
    assert.deepEqual(await stands(), ["", ""]);
  });

  test(`${how}: a file that the line names is still named in it below what is typed`, async () => {
    await starts("виж @ноти.md");
    await all("show(true)");
    await type("друго");
    await all("word(1)");
    await pause(LATER);
    assert.deepEqual([...(await stands()), await w.js("kept.files()")], ["друго\nвиж @ноти.md", "друго\nвиж @ноти.md", [[10, "ноти.md"]]]);
    assert.equal(await w.js(`document.querySelector(".marks mark").textContent`), "@ноти.md");
  });

  test(`${how}: the same words typed again are not doubled`, async () => {
    await starts("виж @ноти.md");
    await all("show(true)");
    await type("виж @ноти.md");
    await all("word(1)");
    await pause(LATER);
    assert.deepEqual([...(await stands()), await w.js("kept.files()")], ["виж @ноти.md", "виж @ноти.md", [[4, "ноти.md"]]]);
  });

  test(`${how}: what is typed long before the word to the first panel does not push the line out`, async () => {
    await starts();
    await all("show(true)", "show(false)", "show(true)", "word(2)");
    if (each) return void (await all("word(1)"));
    await type("друго");
    await pause(LATER);
    await all("word(1)");
    await pause(LATER);
    assert.deepEqual(await stands(), [`друго\n${KEPT}`, `друго\n${KEPT}`]);
  });

  for (const [text, whole] of [[KEPT, `друго\n${KEPT}`], ["", "друго"]]) {
    const kept = text ? "over a kept line" : "with nothing kept";

    test(`${how}: what is typed before the first word is on the disk also when its panel has left, ${kept}`, async () => {
      await starts(text);
      await all("show(true)");
      await type("друго");
      await all("show(false)", "word(1)");
      await w.until(`kept.disk() === ${JSON.stringify(whole)}`, 700);
    });

    test(`${how}: and when the conversation or the window is closed before that word, ${kept}`, async () => {
      for (const way of ["close", "keep"]) {
        await starts(text);
        await all("show(true)");
        await type("друго");
        await w.js(`void kept.${way}().then(() => (window.disk = kept.disk()), (e) => (window.disk = String(e)), (window.disk = null))`);
        await pause(100);
        await all("word(1)");
        await w.until("window.disk !== null");
        assert.equal(await w.js("window.disk"), whole, way);
      }
    });
  }

  test(`${how}: a line that the person has emptied or sent does not come back`, async () => {
    await starts();
    await all("show(true)", "word(1)");
    // At once: the page has told the bridge nothing yet.
    await empty();
    await all("show(false)", "show(true)", "word(2)");
    await pause(LATER);
    assert.deepEqual(await stands(), ["", ""]);

    await starts();
    await all("show(true)", "word(1)");
    await w.click(LINE);
    await w.enter();
    await w.until(`kept.asked().includes("say ${KEPT}")`);
    await all("show(false)", "show(true)", "word(2)");
    await pause(LATER);
    assert.deepEqual(await stands(), ["", ""]);
  });

  test(`${how}: one that is typed now comes back once after leaving, and is not doubled`, async () => {
    await starts("");
    await all("show(true)", "word(1)");
    await type("ново");
    await all("show(false)", "show(true)", "word(2)");
    await pause(LATER);
    assert.deepEqual(await stands(), ["ново", "ново"]);
  });
}

test("a conversation is closed only after its line is on the disk", async () => {
  await begin("");
  await all("show(true)", "word(1)", "slow()");
  await type("бавно");
  await w.until(`kept.asked().includes("typed бавно")`);
  await w.js("void kept.close()");
  await pause(200);
  assert.ok(!(await w.js("kept.asked()")).includes("close"));
  await w.js("kept.fast()");
  await w.until(`kept.asked().includes("close")`);
  assert.equal((await stands())[1], "бавно");
});

test("a refusal of the disk is told, and the line is given to it again", async () => {
  await begin();
  await all("show(true)", "word(1)", `refuse("Дискът отказа.")`);
  await empty();
  await w.until(`document.querySelector("header [role=alert]")`);
  assert.deepEqual([await w.text("header [role=alert]"), ...(await stands())], ["Дискът отказа.", "", KEPT]);
  await all(`refuse("")`, "show(false)");
  await w.until(`kept.disk() === ""`);
});

test("in an empty field the typing goes on after the line that came", async () => {
  await begin();
  await all("show(true)");
  await w.click(LINE);
  await all("word(1)");
  await w.insert(" докрай");
  await pause(LATER);
  assert.deepEqual(await stands(), [`${KEPT} докрай`, `${KEPT} докрай`]);
});

test("a word that holds what this page has given itself is no news", async () => {
  await begin("", true, true);
  await all("show(true)", "show(false)", "show(true)", "word(2)");
  await type("ново");
  await w.until(`kept.disk() === "ново"`);
  await w.insert(" две");
  await all("word(1)");
  await pause(LATER);
  assert.deepEqual(await stands(), ["ново две", "ново две"]);
});

test("a conversation can be closed also when its first word never comes", async () => {
  await begin("");
  await all("show(true)");
  await type("друго");
  await w.js(`void kept.close()`);
  await w.until(`kept.asked().includes("close")`);
  assert.equal(await w.js("kept.disk()"), "друго");
});

test("a page that is loaded again takes nothing off the disk", async () => {
  await begin();
  await all("show(true)", "word(1)", "again()", "show(true)", "word(2)");
  await pause(LATER);
  assert.equal((await stands())[1], KEPT);
});

test("and has the line, when the bridge gives it to every panel", async () => {
  await begin(KEPT, true);
  await all("show(true)", "word(1)", "again()", "show(true)", "word(2)");
  await pause(LATER);
  assert.deepEqual(await stands(), [KEPT, KEPT]);
});

test("the page had no error", () => assert.deepEqual(w.problems, []));
