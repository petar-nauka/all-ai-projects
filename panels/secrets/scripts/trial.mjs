// Works in the built trial window as a person would, on a desktop of Windows that nobody sees. Every
// secret is made up, and a stand-in plays the clipboard: that of the person at the computer is neither
// read nor written, so no key here copies or pastes.
//   npm run trial -- [folder for pictures]
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { checks, steady, until } from "../../terminal/scripts/wait.mjs";
import { SIGNS } from "./signs.mjs";
import { leftOver, open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
if (pictures) mkdirSync(pictures, { recursive: true });
const all = checks();
const { check, after } = all;
const part = (name) => console.log(`\n${name}`);
const q = JSON.stringify;

/** The made-up values: the three that the window begins with, and those that this script writes. */
const SHOP = "example-shop-key-not-real";
const SITE = "примерна парола, не е истинска";
const LINES = "-----BEGIN EXAMPLE-----\nnot-a-real-key-line-1\nnot-a-real-key-line-2\n-----END EXAMPLE-----";
const TYPED = "example typed\nsecond line, not real";
const NEWER = "example-newer-not-real";
const VALUES = [SHOP, SITE, LINES, "not-a-real-key-line-1", TYPED, "second line, not real", NEWER];

let w = await open(pictures);
const js = (what) => w.js(what);
const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim() ?? null`);
const has = (selector) => js(`!!document.querySelector(${q(selector)})`);
const names = () => js(`[...document.querySelectorAll("[data-name]")].map(e=>e.textContent)`);
const row = (number, what = "") => `[data-secret="${number}"] ${what}`.trim();
const press = (number, what) => w.click(row(number, `[data-do=${what}]`));
/** What the stand-in holds, as the window shows it. */
const place = () => js(`document.querySelector("#in-place").textContent`);
const value = (number) => js(`document.querySelector(${q(row(number, "[data-value]"))})?.textContent ?? null`);
/** Which of the values are anywhere in the page, the strip of the stand-in apart. */
const onPage = () => js(`(()=>{const m=document.querySelector("main"),t=m.outerHTML+[...m.querySelectorAll("input,textarea")].map(e=>e.value).join("\\n");return ${q(VALUES)}.filter(v=>t.includes(v))})()`);
const box = async (selector, on) => {
  if ((await js(`document.querySelector(${q(selector)}).checked`)) !== on) await w.click(selector);
};
const act = () => w.click("dialog [data-do=act]");
const problem = () => text("dialog [data-problem]");
const news = () => text("[data-news]");
const file = () => join(w.place, "data", "secrets.desk");
/** As „Постави“ does it, but the event is made by the page: nobody's clipboard is read. */
const paste = async (field, words) => {
  await js(`document.querySelector("[data-field=${field}]").dispatchEvent(new ClipboardEvent("paste",{bubbles:true,cancelable:true}))`);
  await w.type(`[data-field=${field}]`, words);
};
const STAYS = "Запазено. Копието, от което постави стойността, още е в Windows: копирай нещо друго върху него, а ако ползваш Win+V, изтрий го и оттам.";
/** The page away and back: it asks for the list again. */
const again = async () => {
  await box("#there", false);
  await box("#there", true);
};

try {
  part("The page");
  await check("the three made-up secrets", names, ["Ключ за магазина", "Парола за сайта", "Ключ от няколко реда"]);
  await check("for which projects they are", () => js(`[...document.querySelectorAll("[data-for]")].map(e=>e.textContent)`), ["за Магазин", "за Магазин, Сайт на списанието", "за никой проект"]);
  await check("the hour of the last change", () => js(`/^променена на \\d+ [а-я]+ 20\\d\\d, \\d\\d:\\d\\d$/.test(document.querySelector("[data-changed]").textContent)`));
  await check("one of them asks every time", () => js(`[...document.querySelectorAll("[data-secret]")].map(e=>!!e.querySelector("[data-ask]"))`), [false, true, false]);
  await check("what the place guards from, and what not", async () => /^Пази от друг потребител и друг компютър, но не и от програма, която работи от твое име; .*нулирана, а не сменена/.test(await text("[data-guards]")));
  await check("that line is under the name of the page and its button", () => js(`document.querySelector("[data-guards]").getBoundingClientRect().top>=document.querySelector("[data-do=add]").getBoundingClientRect().bottom`));
  await check("no value is in the page", onPage, []);
  await w.picture("01-page-light");

  part("A value is shown only while the button is held");
  await w.hold(row(1, "[data-do=show]"), async () => {
    await check("held: it is there", () => value(1), SHOP);
    await check("and it cannot be marked for a copy", () => js(`getComputedStyle(document.querySelector("[data-value]")).userSelect`), "none");
    await w.picture("02-shown-light");
  });
  await check("let go elsewhere in the window: it is gone", onPage, []);
  await w.hold(row(3, "[data-do=show]"), () => check("one of several lines, exactly", () => value(3), LINES));
  await check("gone too", onPage, []);
  for (const code of ["Space", "Enter"]) {
    await js(`document.querySelector(${q(row(2, "[data-do=show]"))}).focus()`);
    await w.key(code, undefined, 3, () => check(`${code} held down shows it`, () => value(2), SITE));
    await check(`${code} let go hides it`, onPage, []);
  }
  await w.hold(row(1, "[data-do=show]"), async () => {
    await check("held again", () => value(1), SHOP);
    await js(`window.dispatchEvent(new FocusEvent("blur"))`);
    await check("another window in front hides it, though the button is held", onPage, []);
  });
  // Let go before the answer has come. Every value that is ever on the page is written down, and the
  // one that is held after it says when the earlier answer must have come too.
  await js(`(()=>{window.seen=[];new MutationObserver(()=>{const v=document.querySelector("[data-value]")?.textContent;if(v&&!seen.includes(v))seen.push(v)}).observe(document.querySelector("main"),{subtree:true,childList:true,characterData:true});
    const b=document.querySelector(${q(row(1, "[data-do=show]"))});b.focus();b.dispatchEvent(new KeyboardEvent("keydown",{key:" ",bubbles:true,cancelable:true}));b.dispatchEvent(new KeyboardEvent("keyup",{key:" ",bubbles:true}))})()`);
  // By the key and not the mouse: a value that comes late moves the rows, and a press would miss the button.
  const later = async () => {
    await js(`document.querySelector(${q(row(3, "[data-do=show]"))}).focus()`);
    await w.key("Space", undefined, 1, () => w.until(`document.querySelector("[data-value]")?.textContent===${q(LINES)}`));
  };
  await after("a press that is shorter than the answer never shows the value", later, () => js("seen"), [LINES]);
  await w.hold(row(1, "[data-do=show]"), async () => {
    await w.drawn();
  }, "right");
  await check("the right button shows nothing", () => value(1), null);

  part("A copy, and its end after 30 seconds");
  await press(1, "copy");
  const begun = Date.now();
  await check("it is in the place for copied things", place, SHOP);
  await check("the page says so, and how long", async () => /^Копирано: „Ключ за магазина“\. Ще се изчисти след (30|29) сек\. Изчисти сега$/.test(await text("[data-copied]")));
  await check("the value did not come to the page", onPage, []);
  await w.picture("03-copied-light");
  await box("#there", false);
  await box("#there", true);
  await check("the page went away and came back: the time goes on", async () => /след (29|28|27|26|25) сек/.test(await text("[data-left]")));
  await w.until(`document.querySelector("#in-place").textContent==="нищо"`);
  const long = (Date.now() - begun) / 1000;
  check(`cleared after ${long.toFixed(1)} s`, long > 29 && long < 33);
  await check("and said", async () => [await has("[data-copied]"), await news()], [false, "Тайната вече не е в копираното."]);

  await press(2, "copy");
  await check("another one", place, SITE);
  await w.click("[data-do=clear]");
  await check("cleared at once", async () => [await place(), await has("[data-copied]"), await news()], ["нищо", false, "Тайната вече не е в копираното."]);

  await press(1, "copy");
  await check("copied", place, SHOP);
  await w.click("#other");
  await check("then something else is copied", place, "изречение от писмо");
  await w.click("[data-do=clear]");
  await check("that is not ours and stays", async () => [await place(), await has("[data-copied]")], ["изречение от писмо", false]);

  await box("#busy", true);
  await press(1, "copy");
  await check("another program holds the place: said beside the secret", () => text(row(1, "[data-refused]")), "Друга програма държи копираното. Опитай пак след малко.");
  await box("#busy", false);
  await press(1, "copy");
  await check("then it goes", async () => [await place(), await has("[data-refused]")], [SHOP, false]);
  await box("#busy", true);
  await w.click("[data-do=clear]");
  await check("cannot be cleared now: said", news, "Друга програма държи копираното. Опитай пак след малко.");
  await check("and after its time it is said that it is late", () => text("[data-copied] p"), "Друга програма държи копираното и то още не е изчистено. Опитвам всяка секунда.");
  await w.picture("04-late-light");
  await box("#busy", false);
  await check("cleared as soon as it can be", async () => [await place(), await has("[data-copied]")], ["нищо", false]);

  part("A new one");
  await w.click("[data-do=add]");
  await check("a new one is for all projects", () => js(`document.querySelector("dialog [data-whom]:checked").dataset.whom`), "all");
  await w.picture("05-new-light");
  await w.click("dialog [data-whom=chosen]");
  await js(`document.querySelector("[data-field=name]").focus()`);
  await check("the projects of the window", () => js(`[...document.querySelectorAll("dialog [data-project]")].map(e=>e.dataset.project+" "+e.checked)`), ["1 false", "2 false", "3 false", "4 false"]);
  await check("the keyboard is on the name", () => js(`document.activeElement.dataset.field`), "name");
  await act();
  await check("without a name", problem, "Напиши име.");
  await w.type("[data-field=name]", "ключ ЗА магазина");
  await act();
  await check("without a value", problem, "Постави или напиши стойността.");
  await paste("value", `${TYPED}\n`);
  await check("what was missing is no longer said", problem, null);
  const hidden = () => js(`getComputedStyle(document.querySelector("[data-field=value]")).webkitTextSecurity`);
  await check("the lines are kept, and hidden", async () => [await js(`document.querySelector("[data-field=value]").value`), await hidden()], [`${TYPED}\n`, "disc"]);
  await w.picture("05-form-light");
  await w.hold("dialog [data-do=show]", () => check("seen while the button is held", hidden, "none"));
  await check("and hidden again", hidden, "disc");
  // Events made by the page: nothing reaches the clipboard of anybody.
  await check("the field lets nothing out", () => js(`["copy","cut"].map(t=>{const e=new ClipboardEvent(t,{bubbles:true,cancelable:true});document.querySelector("[data-field=value]").dispatchEvent(e);return e.defaultPrevented})`), [true, true]);
  await act();
  await check("the name is taken, in any letters", problem, "Вече има тайна с това име.");
  await check("an empty line at the end is said", () => text("[data-edges]"), "В началото или в края на стойността има празен знак или нов ред. Махни го");
  await w.click("[data-do=trim]");
  await check("and taken off", async () => [await js(`document.querySelector("[data-field=value]").value`), await has("[data-edges]")], [TYPED, false]);
  await w.type("[data-field=name]", "Нов ключ");
  await w.type("[data-field=address]", `https://shop.example.com/${TYPED.split("\n")[0]}`);
  await w.type("[data-field=note]", TYPED.split("\n")[0]);
  await act();
  await check("the value itself may not stand in the note", problem, "Самата стойност стои в името, в адреса или в бележката. Махни я оттам: сесиите ги виждат.");
  await w.type("[data-field=address]", "https://shop.example.com");
  await w.type("[data-field=note]", "sk-example-made-up-1");
  await js(`new Promise((done)=>{const b=document.querySelector("dialog [data-do=act]");const free=(then)=>b.disabled?requestAnimationFrame(()=>free(then)):then();b.click();requestAnimationFrame(()=>free(()=>{b.click();requestAnimationFrame(()=>free(done))}))})`);
  await check("another key in the note is asked about", problem, "Това прилича на ключ или парола, а сесиите виждат името, адреса и бележката. Ако е така, премести го в „Стойност“. Ако не е, натисни „Запази“ още веднъж.");
  await check("and a double press is no answer", () => has("dialog"));
  await w.type("[data-field=note]", "заглавка X-Shop-Key");
  await box("dialog [data-project='3']", true);
  await box("dialog [data-project='1']", true);
  await box("dialog [data-field=ask]", true);
  await act();
  await check("it is in the list", names, ["Ключ за магазина", "Парола за сайта", "Ключ от няколко реда", "Нов ключ"]);
  await check("with its projects and its mark", async () => [await text(row(4, "[data-for]")), await has(row(4, "[data-ask]")), await has("dialog")], ["за Лаборатория, Магазин", true, false]);
  await check("the address and the note stand in the list", async () => [await text(row(4, "[data-address]")), await text(row(4, "[data-note]"))], ["https://shop.example.com", "заглавка X-Shop-Key"]);
  await check("the value stayed nowhere in the page", onPage, []);
  await check("that what was pasted is still in the clipboard is said, with what to do", news, STAYS);
  await w.picture("05-saved-light");
  await check("and the program clears nothing that it did not copy", async () => [await place(), await has("[data-copied]")], ["нищо", false]);
  await w.hold(row(4, "[data-do=show]"), () => check("and it is the one that was typed", () => value(4), TYPED));
  const inFile = (what) => [Buffer.from(what), Buffer.from(what, "utf16le")].some((form) => readFileSync(file()).includes(form));
  await check("neither a value nor a name can be read in the file", () => [...VALUES, "Нов ключ", "Магазин"].filter(inFile), []);

  part("For all projects");
  const whom = () => js(`[document.querySelector("dialog [data-whom]:checked").dataset.whom,document.querySelectorAll("dialog [data-project]").length]`);
  await press(4, "change");
  await check("one for chosen projects opens so", whom, ["chosen", 4]);
  await w.click("dialog [data-whom=all]");
  await check("for all there is nothing to tick, and it is said who may ask", async () => [await whom(), (await text("dialog fieldset")).includes("Програмата пак пита теб")], [["all", 0], true]);
  await w.picture("05-for-all-light");
  await act();
  await check("the list says it in words", () => text(row(4, "[data-for]")), "за всички проекти, и за новите");
  await press(4, "change");
  await check("and the form opens with it", whom, ["all", 0]);
  await w.click("dialog [data-whom=chosen]");
  await box("dialog [data-project='1']", true);
  await box("dialog [data-project='3']", true);
  await act();
  await check("back to chosen ones", () => text(row(4, "[data-for]")), "за Магазин, Лаборатория");

  part("A change");
  await press(4, "change");
  await check("the form has everything but the value", () => js(`(()=>{const d=document.querySelector("dialog"),f=(n)=>d.querySelector("[data-field="+n+"]");return [f("name").value,f("value").value,f("ask").checked,...[...d.querySelectorAll("[data-project]")].map(e=>e.checked)]})()`), ["Нов ключ", "", true, true, false, true, false]);
  await check("with the address and the note", () => js(`["address","note"].map((n)=>document.querySelector("[data-field="+n+"]").value)`), ["https://shop.example.com", "заглавка X-Shop-Key"]);
  await w.picture("05-change-light");
  await w.type("[data-field=name]", "Друго име");
  await w.type("[data-field=address]", "https://new.example.com");
  await box("dialog [data-project='3']", false);
  await act();
  await check("nothing was pasted, and nothing is said of it", news, "");
  await check("the name and the projects are others", async () => [await text(row(4, "[data-name]")), await text(row(4, "[data-for]"))], ["Друго име", "за Магазин"]);
  await check("another address without the key typed again", () => text(row(4, "[data-address]")), "https://new.example.com");
  await w.hold(row(4, "[data-do=show]"), () => check("the value is the old one", () => value(4), TYPED));
  await press(4, "change");
  await w.type("[data-field=value]", NEWER);
  await w.key("Escape");
  await check("Esc leaves everything", async () => [await has("dialog"), await onPage()], [false, []]);
  await w.hold(row(4, "[data-do=show]"), () => check("also the value", () => value(4), TYPED));
  await press(4, "change");
  await w.type("[data-field=value]", NEWER);
  await act();
  await w.until(`!document.querySelector("dialog")`);
  await check("typed by hand: nothing is said either", news, "");
  await w.hold(row(4, "[data-do=show]"), () => check("a new value", () => value(4), NEWER));
  await press(4, "change");
  await paste("value", NEWER);
  await act();
  await w.until(`!document.querySelector("dialog")`);
  await check("a pasted new value: said", news, STAYS);
  await press(4, "change");
  await check("until the next press", news, "");
  await paste("value", NEWER);
  await paste("name", "Друго име");
  await act();
  await w.until(`!document.querySelector("dialog")`);
  await check("the name was copied after it: the value is there no more", news, "");

  part("A removal");
  await press(4, "remove");
  await check("it asks", () => text("dialog"), "Да премахна ли „Друго име“? Тайната се изтрива от файла и не може да се върне. Ако ключът още важи, спри го и там, откъдето е взет. Премахни Откажи");
  await w.picture("06-remove-light");
  await w.click("dialog [data-do=cancel]");
  await check("„Откажи“ leaves it", async () => (await names()).length, 4);
  await press(4, "remove");
  await act();
  await check("and „Премахни“ removes it", names, ["Ключ за магазина", "Парола за сайта", "Ключ от няколко реда"]);

  part("A file that does not open");
  const good = readFileSync(file());
  const spoilt = Buffer.from(good.map((b, i) => (i === good.length - 40 ? b ^ 1 : b)));
  writeFileSync(file(), spoilt);
  await again();
  await check("damaged: said, and nothing can be added", async () => [await text("[data-trouble] p"), await js(`document.querySelector("[data-do=add]").disabled`)], ["Файлът с тайните е повреден и не се отваря. Не е променен.", true]);
  await w.picture("07-damaged-light");
  check("the file is as it was", readFileSync(file()).equals(spoilt));
  // As if another user had made it: the name of the key is one that is not here.
  const other = Buffer.from(good);
  other.fill(0x5a, other.indexOf(10) + 25, other.indexOf(10) + 41);
  writeFileSync(file(), other);
  await w.click("[data-do=again]");
  await check("of another user: said so", async () => (await text("[data-trouble] p")).startsWith("Windows не отваря файла с тайните. Направен е от друг потребител"));
  writeFileSync(file(), "project-desk-secrets 3\nsomething");
  await w.click("[data-do=again]");
  await check("of a newer version: no new file is offered", async () => [await js(`document.querySelector("[data-trouble]").dataset.trouble`), await has("[data-do=aside]")], ["newer", false]);
  writeFileSync(file(), good);
  await w.click("[data-do=again]");
  await check("the good file again: all are there", async () => (await names()).length, 3);
  writeFileSync(file(), other);
  await again();
  await w.click("[data-do=aside]");
  await check("a new file asks first", async () => (await text("dialog")).startsWith("Да започна ли нов файл с тайни? Старият файл остава"));
  await act();
  await check("the new one is empty, and the old one has a name", async () => [await has("[data-empty]"), await news()], [true, "Започнат е нов файл. Старият е в папката с данните под името secrets.not-opened-1.desk."]);
  check("and is whole", readFileSync(join(w.place, "data", "secrets.not-opened-1.desk")).equals(other));
  await w.picture("08-empty-light");

  part("With the keyboard alone");
  await js(`document.querySelector("[data-do=add]").focus()`);
  await w.key("Enter");
  await w.until(`document.activeElement?.dataset.field==="name"`);
  await w.send("Input.insertText", { text: "От клавиатурата" });
  await w.key("Tab");
  await w.send("Input.insertText", { text: SHOP });
  await w.key("Enter");
  await check("Enter in the value is a new line", () => js(`document.querySelector("[data-field=value]").value`), `${SHOP}\n`);
  await w.key("Backspace");
  await w.key("Shift+Tab");
  await w.key("Enter");
  await check("Enter in the name keeps it", names, ["От клавиатурата"]);
  writeFileSync(file(), good);
  await again();
  await check("the first three again", async () => (await names()).length, 3);

  part("The look");
  const c = colours(w, check);
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the page", look, theme, [["body", "backgroundColor", "page"], ["[data-secret]", "backgroundColor", "card"], [".secrets", "color", "text"], ["[data-guards]", "color", "soft"], ["[data-for]", "color", "soft"]]);
    await press(2, "change");
    await c.have("the form", look, theme, [["dialog", "backgroundColor", "float"], ["[data-field=value]", "backgroundColor", "field"], ["[data-field=value]", "color", "on-field"], ["[data-field=value]::placeholder", "color", "field-hint"]]);
    await w.key("Escape");
    await w.until(`!document.querySelector("dialog")`);
  }
  const f = forms(w, check, c.choose, ".secrets", SIGNS);
  await press(1, "copy");
  await check("copied", place, SHOP);
  await f.place("the page with a copy");
  await w.click("[data-do=clear]");
  await w.click("[data-do=add]");
  await w.type("[data-field=value]", ` ${SHOP}`);
  await f.place("the form");
  await w.key("Escape");
  await press(1, "remove");
  await f.place("the question of a removal");
  await w.key("Escape");
  await w.until(`!document.querySelector("dialog")`);
  writeFileSync(file(), spoilt);
  await again();
  await w.until(`!!document.querySelector("[data-trouble]")`);
  await f.place("a damaged file");
  writeFileSync(file(), good);
  await again();
  console.log(`     ${f.told()}`);

  await c.choose("modern", "dark");
  await w.picture("09-page-dark");
  await w.hold(row(3, "[data-do=show]"), async () => {
    await w.until(`!!document.querySelector("[data-value]")`);
    await w.picture("10-shown-dark");
  });
  await press(2, "change");
  await w.type("[data-field=value]", TYPED);
  await w.picture("11-form-dark");
  await w.key("Escape");
  await c.choose("2026", "light");
  await w.picture("12-page-2026-light");
  await c.choose("2026", "dark");
  await w.picture("13-page-2026-dark");
  await c.choose("modern", "light");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 700, deviceScaleFactor: 1, mobile: false });
  await w.until("innerWidth===640");
  await check("at 640 points nothing goes out of the page", () => js(`document.querySelector(".list").scrollWidth<=document.querySelector(".list").clientWidth&&document.documentElement.scrollWidth<=innerWidth`));
  await w.picture("14-narrow-light");
  await w.send("Emulation.clearDeviceMetricsOverride");
  // Until the page is wide again a press would go to where the button stood in the narrow window.
  await w.until("innerWidth!==640");
  await steady("the button for a copy", () => js(`(({x,y})=>[x,y])(document.querySelector(${q(row(1, "[data-do=copy]"))}).getBoundingClientRect())`));

  part("The end of the window, and the next start");
  await press(1, "copy");
  await check("copied just before the end", () => readFileSync(join(w.place, "clipboard.txt"), "utf8"), "holds");
  check("no fault in the page", w.problems, []);
  const folder = w.place;
  await w.close({ keep: true });
  await check("the window that ends clears it", () => readFileSync(join(folder, "clipboard.txt"), "utf8"), "empty");
  /** Every file that the window left, the browser's own among them. */
  const files = (at) => readdirSync(at, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(join(at, e.name)) : [join(at, e.name)]));
  const left = files(folder);
  /** The browser holds some of them for a moment after the window is gone, and takes its own temporary ones away. */
  const whole = (one) => until(`${one} to be free`, () => (existsSync(one) ? readFileSync(one) : Buffer.alloc(0)), Buffer.isBuffer);
  const shapes = VALUES.flatMap((v) => [Buffer.from(v), Buffer.from(v, "utf16le")]);
  const holding = [];
  for (const one of left) {
    const bytes = await whole(one);
    if (shapes.some((form) => bytes.includes(form))) holding.push(one);
  }
  const size = left.reduce((sum, one) => sum + (statSync(one, { throwIfNoEntry: false })?.size ?? 0), 0);
  check(`no value in any of the ${left.length > 50 ? "many" : left.length} files that the window left`, [holding, left.length > 50, size > 1e6], [[], true, true]);
  console.log(`     ${left.length} files, ${(size / 1e6).toFixed(1)} MB`);

  w = await open(pictures, folder);
  await check("at the next start they are there", names, ["Ключ за магазина", "Парола за сайта", "Ключ от няколко реда"]);
  await w.hold(row(2, "[data-do=show]"), () => check("with their values", () => value(2), SITE));
  check("no fault in the page then", w.problems, []);
} catch (why) {
  all.failed++;
  console.log(`FAIL ${why.stack ?? why}\n${w.problems.join("\n")}`);
} finally {
  await w.close().catch((why) => check("the window closes", `${why.message}`));
}
await check("nothing of the window is left", leftOver, []);
check("nor its folder", existsSync(w.place), false);
process.exitCode = all.finish(115);
