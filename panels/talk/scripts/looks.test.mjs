// The conversation in the seven looks of 2027, on the page: what each look draws, whether every word
// can be read, and that nothing that is heard or pressed has changed. The two older looks give none of
// the names, so they are measured only for that. The pictures: `node scripts/looks.mjs <folder>`.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { BOTH, contrasts, dress, nearEdge, SEVEN, TWO } from "./dress.mjs";
import { SCENES, show } from "./looks.mjs";
import { open } from "./page.mjs";

let w;
before(async () => (w = await open({ looks: true })));
after(() => w?.close());

/** What is drawn there, and what a value of the look is in the same words. */
const drawn = (selector, property) => {
  const [, own, pseudo] = /^(.*?)(::[\w-]+)?$/.exec(selector);
  return w.js(`(()=>{const e=document.querySelector(${JSON.stringify(own)});return e?getComputedStyle(e,${JSON.stringify(pseudo ?? null)})[${JSON.stringify(property)}]:"not on the page"})()`);
};
const colour = (name) => w.js(`(()=>{const i=document.createElement("i");document.body.append(i);i.style.color="var(--${name})";const c=getComputedStyle(i).color;i.remove();return c})()`);
const box = (selector) => w.js(`(({x,y,width,height,right,bottom})=>({x,y,width,height,right,bottom}))(document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect())`);

const CHANGE = ".card:has([data-request='1'])";
const ASK = ".card:has([data-request='2'])";

/** The grounds and the marks by which each look is known: the place, the property, the colour by its name. */
const COLOURS = {
  "colour-islands": [
    [".person", "backgroundColor", "chosen"], [".person", "color", "on-chosen"], [".answer li::marker", "color", "accent"],
    [".answer li code", "backgroundColor", "code-ground"], [".answer .code", "backgroundColor", "code-ground"],
    [CHANGE, "backgroundColor", "code-ground"], [ASK, "backgroundColor", "wait-tint"],
    [`${CHANGE} [data-do=decline]`, "backgroundColor", "card"], [`${ASK} [data-do=decline]`, "backgroundColor", "card"],
    [`${ASK} h3::before`, "backgroundColor", "wait-fill"], [`${ASK} h3::before`, "color", "on-wait-fill"], [".write .box", "backgroundColor", "field"], [".write .box", "borderTopColor", "field-line"],
  ],
  islands: [
    [".person", "backgroundColor", "chosen"], [".answer li::marker", "color", "accent"], [".answer .code", "backgroundColor", "code-ground"],
    [CHANGE, "backgroundColor", "code-ground"], [ASK, "backgroundColor", "wait-tint"],
    [`${CHANGE} [data-do=decline]`, "backgroundColor", "card"], [`${ASK} [data-do=decline]`, "backgroundColor", "card"],
    [`${ASK} h3::before`, "backgroundColor", "wait"], [`${ASK} h3::before`, "color", "wait-tint"], [".write .box", "backgroundColor", "field"],
  ],
  project: [
    [".person", "backgroundColor", "p-tint"], [".answer li::marker", "color", "p"], [".answer .code", "backgroundColor", "code-ground"], [".answer .code", "borderTopColor", "line"],
    [CHANGE, "borderTopColor", "line"], [ASK, "backgroundColor", "wait-tint"], [ASK, "borderTopColor", "wait-line"],
    [`${ASK} h3::before`, "color", "wait"], [".write .box", "backgroundColor", "field"],
  ],
  "thin-line": [
    [".person", "backgroundColor", "said"], [".person", "borderBottomColor", "line"], [".answer", "borderBottomColor", "line"], [".answer::after", "color", "soft"],
    [".answer li code", "backgroundColor", "badge"], [".answer .code", "borderTopColor", "line"], [ASK, "boxShadow", "signal"], [`${ASK} .waits`, "color", "wait"],
  ],
  console: [
    [".person", "color", "strong"], [".answer", "borderBottomColor", "line"], [".answer::after", "color", "soft"], [".answer .code", "backgroundColor", "code-ground"],
    [ASK, "backgroundColor", "wait-tint"], [ASK, "boxShadow", "wait-fill"], [`${ASK} .waits`, "color", "wait"], [`${ASK} [data-do=accept]`, "backgroundColor", "wait-fill"], [`${ASK} [data-do=accept]`, "color", "on-wait-fill"],
    [".write", "borderTopColor", "line-strong"],
  ],
  "warm-paper": [
    [".person", "borderLeftColor", "accent"], [".person", "color", "soft"], [".answer li::marker", "color", "accent"], [".answer li code", "backgroundColor", "code-ground"],
    [CHANGE, "backgroundColor", "code-ground"], [ASK, "backgroundColor", "wait-tint"], [".write .box", "backgroundColor", "field"],
  ],
  glass: [
    [".person", "backgroundColor", "said"], [".answer li::marker", "color", "soft"], [".answer .code", "backgroundColor", "code-ground"], [CHANGE, "backgroundColor", "card"], [ASK, "backgroundColor", "card"],
    [`${ASK} h3::before`, "color", "wait"], [".write .box", "borderBottomColor", "field-line"], [".write .box", "borderTopColor", "field-edge"],
  ],
};
/** Those that are no colour. */
const FORMS = {
  "colour-islands": [[".person", "borderTopLeftRadius", "20px"], [".person", "cornerShape", "superellipse(2)"], [CHANGE, "borderTopLeftRadius", "18px"], [".answer h3", "fontSize", "20px"]],
  islands: [[".person", "borderTopLeftRadius", "20px"], [".answer .code", "borderTopLeftRadius", "18px"], [".answer h3", "fontSize", "20px"]],
  project: [[".person", "borderRadius", "12px 12px 4px"], [".answer .code", "borderTopLeftRadius", "8px"]],
  "thin-line": [[".person", "alignSelf", "stretch"], [".answer .code", "borderTopLeftRadius", "0px"]],
  console: [[".person", "alignSelf", "stretch"], [".answer .code", "borderTopLeftRadius", "0px"], [".answer::after", "textTransform", "uppercase"]],
  "warm-paper": [[".person", "borderLeftWidth", "2px"], [".person", "fontStyle", "italic"], [".person", "backgroundColor", "rgba(0, 0, 0, 0)"], [".answer .code", "borderLeftWidth", "0px"], [".answer .code", "borderTopWidth", "1px"]],
  glass: [[".person", "borderRadius", "12px 12px 4px"], [CHANGE, "borderTopWidth", "0px"]],
};
const RECORD = ["thin-line", "console"];

test("each look draws the conversation as its drawing does", async () => {
  await show(w, "day");
  for (const look of SEVEN)
    for (const mode of BOTH) {
      await dress(w, look, mode);
      const wrong = [];
      for (const [selector, property, name] of COLOURS[look]) {
        const [seen, wanted] = [await drawn(selector, property), await colour(name)];
        if (property === "boxShadow" ? !seen.startsWith(wanted) : seen !== wanted) wrong.push(`${selector} ${property}: ${seen}, and --${name} is ${wanted}`);
      }
      for (const [selector, property, wanted] of FORMS[look]) {
        const seen = await drawn(selector, property);
        if (seen !== wanted) wrong.push(`${selector} ${property}: ${seen}, not ${wanted}`);
      }
      assert.deepEqual(wrong, [], `${look}, ${mode}`);
    }
});

test("the question that waits stands on another ground than the change, and its buttons on the same one", async () => {
  const groundOf = (selector) => w.js(`(s=>s.backgroundImage+s.backgroundColor+s.boxShadow)(getComputedStyle(document.querySelector(${JSON.stringify(selector)})))`);
  const plain = (selector) => w.js(`(s=>s.backgroundImage+s.backgroundColor)(getComputedStyle(document.querySelector(${JSON.stringify(selector)})))`);
  await show(w, "day");
  for (const look of SEVEN) {
    await dress(w, look, "light");
    assert.notEqual(await groundOf(ASK), await groundOf(CHANGE), look);
    for (const card of [ASK, CHANGE]) assert.equal(await plain(`${card} .buttons`), await plain(card), `${look}: what is scrolled under the buttons is seen through them`);
  }
});

test("a look with a record has the names at the left, and they are not heard twice", async () => {
  for (const look of [...TWO, ...SEVEN]) {
    await show(w, "day");
    await dress(w, look, "light");
    const shown = [".person::after", ".answer::after"].map(async (name) => (await drawn(name, "content")) !== "none" && (await drawn(name, "display")) !== "none");
    assert.deepEqual(await Promise.all(shown), RECORD.includes(look) ? [true, true] : [false, false], look);
    // Before each message and each answer, once. Edge lists the boxes of the letters too: they are no words.
    const heard = (await w.heard()).filter(({ role, name }) => role === "StaticText" && /^(Ти|Жако)( каза:)?$/.test(name.trim()));
    assert.deepEqual(heard.map(({ name }) => name), ["Ти каза:", "Жако каза:"], look);
    if (look === "warm-paper") {
      assert.equal((await box(".person")).x, (await box(".answer")).x, "a quotation begins where the answer does");
      const [field, words] = [await box(".write .box"), await box(".answer")];
      assert.deepEqual([field.x, field.right], [words.x, words.right], "the place where you write is as wide as the column");
    }
    if (!RECORD.includes(look)) continue;
    assert.deepEqual([await drawn(".person::after", "content"), await drawn(".answer::after", "content")].map((one) => /^"([^"]*)"/.exec(one)?.[1]), ["Ти", "Жако"]);
    const [mine, words, code] = [await box(".person .text"), await box(".answer .page"), await box(".answer .code")];
    assert.ok(mine.x === words.x && words.x === code.x && words.x >= 60, `${look}: the words of both begin under each other, right of the names`);
  }
});

test("every word is at 4.5 to 1 or more, light and dark, and every bullet and sign at 3", async () => {
  const weak = [];
  for (const scene of Object.keys(SCENES)) {
    await show(w, scene);
    for (const look of SEVEN)
      for (const mode of BOTH)
        for (const colour of ["colour-islands", "project"].includes(look) && scene === "day" ? [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] : [1]) {
          await dress(w, look, mode, colour);
          const all = await contrasts(w);
          assert.ok(all.length > 6, `${scene}, ${look}: only ${all.length} words were measured`);
          for (const [where, words, ratio] of all) if (ratio < (/::(marker|before)$/.test(where) ? 3 : 4.5)) weak.push(`${scene}, ${look}, ${mode}, ${colour}: ${where} „${words}“ ${ratio}`);
        }
  }
  assert.deepEqual(weak, []);
});

test("the button that answers a question is that of the theme, in one look the amber of what waits, and can be read under the mouse", async () => {
  await show(w, "day");
  const yes = `${ASK} [data-do=accept]`;
  for (const look of [...TWO, ...SEVEN])
    for (const mode of BOTH) {
      await dress(w, look, mode);
      const [ground, ink] = look === "console" ? ["wait-fill", "on-wait-fill"] : ["button", "on-button"];
      assert.deepEqual([await drawn(yes, "backgroundColor"), await drawn(yes, "color")], [await colour(ground), await colour(ink)], `${look}, ${mode}`);
      await w.js(`document.querySelector("${yes.replaceAll('"', '\\"')}").dataset.show="mouse"`);
      const over = await drawn(yes, "backgroundColor");
      const seen = (await contrasts(w)).filter(([what]) => what.includes("[accept]"));
      await w.js(`delete document.querySelector("${yes.replaceAll('"', '\\"')}").dataset.show`);
      assert.notEqual(over, await colour(ground), `${look}, ${mode}: nothing is seen under the mouse`);
      assert.ok(seen.length && seen.every(([, , ratio]) => ratio >= 4.5), `${look}, ${mode}: ${JSON.stringify(seen)}`);
    }
});

test("the line under an answer is one line where it was one", async () => {
  await show(w, "day");
  for (const look of [...TWO, ...SEVEN]) {
    await dress(w, look, "light");
    const { height } = await box(".answer .under");
    const button = await box(".answer .under [data-do=exact]");
    assert.ok(height < button.height * 1.5, `${look}: the line is ${height} high, and a button in it ${button.height}`);
  }
});

/** The parts of the line under an answer: their places, where its words and those of the answer begin, and
 * the least room that is empty between the sign, the words of the button and who answered. */
const under = () =>
  w.js(`(()=>{
    const u=document.querySelector(".answer .under"),at=(e)=>e.getBoundingClientRect(),c=getComputedStyle(u);
    const [sign,exact,by]=["[data-do=copy]","[data-do=exact]","[data-is=by]"].map(s=>u.querySelector(s));
    const words=document.createRange();words.selectNodeContents(exact);
    const [s,e,b,t]=[sign.firstElementChild,exact,by,words].map(at);
    const size=(n)=>{const i=document.createElement("i");i.style.cssText="position:absolute;width:var("+n+")";u.append(i);const x=at(i).width;i.remove();return x};
    return {rows:b.y>=e.bottom-1?2:1,text:at(document.querySelector(".answer .page")).x,sign:s.x+s.width/2,high:at(sign).height,exact:e.width,words:t.width,by:b.x,cut:by.scrollWidth>by.clientWidth+1||b.right>at(u).right+0.5,
      first:t.x-s.right,second:b.x-t.right,pad:size("--control-pad"),space:size("--control-space")}})()`);
const near = (a, b, what) => assert.ok(Math.abs(a - b) < 0.6, `${what}: ${a}, and not ${b}`);
/** With room it is drawn as if nothing could give: the sign over the first words, the button with its
 * whole space, and who answered after the space of two buttons and 6. */
const spacious = (l, look) => {
  near(l.sign, l.text - 6 + l.high / 2, `${look}: the sign`);
  near(l.exact, l.words + 2 * l.pad + 2, `${look}: the button`);
};
const BESIDE = [455, 700];

test("the line under an answer is one line beside another session too", async () => {
  // Two places side by side in a window 1920 wide. In the looks with islands there is a space between them.
  const half = { ...SCENES.day, size: BESIDE };
  const two = [];
  for (const look of [...TWO, ...SEVEN])
    for (const wide of look.endsWith("islands") ? [455, 448] : [455]) {
      SCENES.half = { ...half, size: [wide, BESIDE[1]] };
      await show(w, "half");
      await dress(w, look, "light");
      const line = await under();
      if (line.rows !== 1) two.push(`${look}, ${wide}`);
      assert.equal(line.cut, false, look);
    }
  delete SCENES.half;
  assert.deepEqual(two, []);
});

test("where the line under an answer has no room, the empty space gives first, then the place at its left, then who answered goes on a second line, whole", async () => {
  const long = SCENES.day.entries.map((one) => (one.kind === "answer" ? { ...one, by: { model: "stand-in-with-a-long-name", effort: "xhigh" } } : one));
  try {
    for (const look of SEVEN) {
      let [rows, seen, gave, left] = [1, 0, 0, 0];
      for (let wide = 620; wide >= 360; wide -= 10) {
        SCENES.half = { ...SCENES.day, size: [wide, BESIDE[1]] };
        await show(w, "half");
        await dress(w, look, "light");
        const line = await under();
        const where = `${look}, ${wide}`;
        assert.equal(line.cut, false, `${where}: a word is cut`);
        assert.ok(line.rows >= rows, `${where}: one line again`);
        rows = line.rows;
        if (rows === 2) {
          seen++;
          spacious(line, where);
          near(line.by, line.text, `${where}: who answered begins under the first words`);
          continue;
        }
        assert.ok(line.first >= 10 && line.second >= 12.5, `${where}: ${JSON.stringify(line)}`);
        const [less, aside] = [line.exact < line.words + 2 * line.pad + 1, line.sign < line.text - 6 + line.high / 2 - 6];
        // It goes to the left only when no empty space is left to give.
        if (aside) assert.ok(line.exact - line.words < 11.5, `${where}: ${JSON.stringify(line)}`);
        gave += less;
        left += aside;
      }
      assert.ok(seen, `${look}: at 360 it is still one line, so the second was not looked at`);
      assert.ok(gave, `${look}: the empty space never gave`);
      assert.equal(left > 0, RECORD.includes(look), `${look}: only a look with the names at the left has a place there`);
      SCENES.half = { ...SCENES.day, size: BESIDE, entries: long };
      await show(w, "half");
      await dress(w, look, "light");
      const line = await under();
      assert.deepEqual([line.rows, line.cut], [2, false], look);
      spacious(line, look);
      near(line.by, line.text, `${look}: a long name`);
    }
  } finally {
    delete SCENES.half;
  }
});

test("where there is room, and in the two older looks everywhere, the line under an answer is drawn as before", async () => {
  try {
    for (const look of [...TWO, ...SEVEN])
      for (const wide of TWO.includes(look) ? [1000, 500, 455, 430, 400, 380] : [1000, 560]) {
        SCENES.half = { ...SCENES.day, size: [wide, BESIDE[1]] };
        await show(w, "half");
        await dress(w, look, "light");
        const line = await under();
        spacious(line, `${look}, ${wide}`);
        if (line.rows === 1) near(line.second, line.pad + 1 + line.space + 6, `${look}, ${wide}: who answered`);
        else near(line.by, line.text, `${look}, ${wide}: who answered`);
      }
  } finally {
    delete SCENES.half;
  }
});

test("the box for writing: the keyboard is seen on it, a named file is marked in its place, and one row stays one row", async () => {
  for (const look of SEVEN) {
    await show(w, "writing");
    await dress(w, look, "light");
    const focus = await colour("focus");
    const ring = `${await drawn(".write .box", "boxShadow")} ${await drawn(".write .box", "borderTopColor")}`;
    const own = (await drawn(".write textarea", "outlineColor")) === focus && (await drawn(".write .box", "display")) === "contents";
    assert.ok(own || ring.includes(focus), `${look}: ${ring}`);
    // The layer with the mark has the same letters in the same places.
    const letters = await w.js(`[".write textarea",".marks"].map(s=>{const e=document.querySelector(s),c=getComputedStyle(e),b=e.getBoundingClientRect();return [b.x+parseFloat(c.borderLeftWidth)+parseFloat(c.paddingLeft),b.y+parseFloat(c.borderTopWidth)+parseFloat(c.paddingTop),c.font,c.letterSpacing]})`);
    assert.deepEqual(letters[1], letters[0], look);
    await show(w, "low");
    const [field, say] = [await box(".write .field"), await box(".write [data-do=say]")];
    assert.ok(say.y < field.bottom && say.x >= field.right, `${look}: the button is beside the line`);
  }
});

test("nothing of a look runs out of its place, also in a narrow one", async () => {
  for (const scene of ["day", "narrow", "question", "wide", "low", "work"]) {
    await show(w, scene);
    for (const look of SEVEN) {
      await dress(w, look, "light");
      const out = await w.js(`[...document.querySelectorAll(".list > *, .card, .card .buttons > *, .box, .box .row > *, .answer .page > *")].filter(e=>e.getClientRects().length&&(b=>b.x<-0.5||b.right>innerWidth+0.5||b.width<1)(e.getBoundingClientRect())).map(e=>e.className||e.localName)`);
      assert.deepEqual(out, [], `${scene}, ${look}`);
      assert.equal(await w.js(`(p=>p.scrollWidth>p.clientWidth)(document.querySelector(".panel"))`), false, `${scene}, ${look}`);
    }
  }
});

/** Where the letters of an element are, without the names at the left and the marks. */
const letters = (selector) => w.js(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});const n=[...e.childNodes].find(n=>n.nodeType===3&&n.data.trim());const r=document.createRange();r.selectNodeContents(n);const {x,y,height}=r.getClientRects()[0];return {x,y,height}})()`);
const middle = ({ y, height }) => y + height / 2;

test("no word and no button touches the edge of the panel", async () => {
  for (const scene of ["day", "work", "low", "narrow"]) {
    await show(w, scene);
    for (const look of [...TWO, ...SEVEN]) {
      await dress(w, look, "light");
      assert.deepEqual(await nearEdge(w), [], `${scene}, ${look}`);
    }
  }
});

test("in a record each row has one line between it and the next, and the line for writing too", async () => {
  for (const look of RECORD) {
    await show(w, "work");
    await dress(w, look, "light");
    const rows = await w.js(`[...document.querySelectorAll(".list > *")].map(e=>[e.classList[0],parseFloat(getComputedStyle(e).borderTopWidth),parseFloat(getComputedStyle(e).borderBottomWidth)])`);
    const speaks = (one) => ["person", "answer"].includes(one[0]);
    for (const [n, row] of rows.entries()) if (n && speaks(row)) assert.equal(rows[n - 1][2] + row[1], 1, `${look}: between ${rows[n - 1][0]} and ${row[0]}`);
    await show(w, "day");
    const [card, write] = [await box(ASK), await box(".write")];
    assert.equal(write.y, card.bottom - 1, `${look}: the line of the card and that of the line for writing are one`);
    // What waits stands low in the place, away from the conversation or right under it.
    const line = await colour("line");
    assert.deepEqual([await drawn(CHANGE, "borderTopWidth"), await drawn(CHANGE, "borderTopColor"), await drawn(ASK, "borderTopWidth")], ["1px", line, "0px"], `${look}: a line above the first that waits, and one between two`);
    assert.equal((await box(".dock")).y, (await box(".list")).bottom - 1, `${look}: it lies on the last line of the conversation`);
  }
});

test("the sign and the name of a question stand beside its first words, in every place", async () => {
  for (const look of SEVEN)
    for (const scene of ["day", "narrow", "low"]) {
      await show(w, scene);
      await dress(w, look, "light");
      const card = scene === "day" ? ASK : ".card.asks";
      const parts = await w.js(`document.querySelector(${JSON.stringify(`${card} .waits`)}).getClientRects().length`);
      assert.equal(parts, 1, `${look}, ${scene}: „чака теб“ is in one piece`);
      const [title, waits, whole] = [await letters(`${card} h3`), await letters(`${card} .waits`), await box(`${card} h3`)];
      if (RECORD.includes(look)) {
        if (look === "thin-line") assert.ok(Math.abs(middle(title) - middle(waits)) < 3, `${look}, ${scene}: ${JSON.stringify([title, waits])}`);
      } else assert.ok(title.y - whole.y < 8 && title.x - whole.x >= 24, `${look}, ${scene}: the title ${JSON.stringify(title)} is under the sign, and not beside it`);
      // The sign has no element of its own: where it is, is reckoned.
      const top = await w.js(`(()=>{const e=document.querySelector(${JSON.stringify(`${card} h3`)}),s=getComputedStyle(e,"::before");return s.display==="none"?null:parseFloat(s.top)+parseFloat(s.marginTop)+parseFloat(s.height)/2+(e.closest(".card").getBoundingClientRect().y+parseFloat(getComputedStyle(e.closest(".card")).borderTopWidth))})()`);
      const beside = look === "console" ? waits : title;
      if (look !== "thin-line") assert.ok(Math.abs(top - middle(beside)) < 4, `${look}, ${scene}: the middle of the sign is at ${top}, and of the words at ${middle(beside)}`);
    }
});

test("only the name over the code is in the letters of the look, and the head of a table is on the ground of a word of code", async () => {
  for (const look of SEVEN) {
    await show(w, "day");
    await dress(w, look, "light");
    for (const what of ["fontFamily", "fontStyle"]) assert.equal(await drawn(".answer .bar button", what), await drawn(".answer .under [data-do=exact]", what), look);
    await show(w, "work");
    assert.equal(await drawn(".answer th", "backgroundColor"), await drawn(".answer p code", "backgroundColor"), look);
  }
});

test("no error on the page", () => assert.deepEqual(w.problems, []));
