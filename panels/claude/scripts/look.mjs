// The look, the keyboard and what a program that reads the screen is given, in the built trial
// window: `npm run trial:look`. With a folder as an argument the pictures are kept there.
import { resolve } from "node:path";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { counter, hands } from "./hands.mjs";
import { open } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
const { count, check } = counter();
const q = JSON.stringify;

/** The contrast of every text that is on the page, as its colours come together on the screen. What is
 * switched off is apart. */
const CONTRAST = `(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
  const rgba=v=>{c.clearRect(0,0,1,1);c.fillStyle=v;c.fillRect(0,0,1,1);const d=[...c.getImageData(0,0,1,1).data];return [d[0],d[1],d[2],d[3]/255]};
  const over=(a,b)=>[0,1,2].map(i=>a[i]*a[3]+b[i]*(1-a[3])).concat(1);
  const light=([r,g,b])=>{const [x,y,z]=[r,g,b].map(v=>(v/=255)<=.04045?v/12.92:((v+.055)/1.055)**2.4);return .2126*x+.7152*y+.0722*z};
  const ground=e=>{const all=[];for(;e;e=e.parentElement){const v=rgba(getComputedStyle(e).backgroundColor);if(v[3])all.push(v);if(v[3]===1)break}return all.reduceRight((below,v)=>over(v,below),[255,255,255,1])};
  window.contrasts=()=>{const found=[];
    const add=(e,words,part)=>{const s=getComputedStyle(e,part),b=ground(e);let o=part?+s.opacity:1;for(let p=e;p;p=p.parentElement)o*=+getComputedStyle(p).opacity;
      const v=rgba(s.color);v[3]*=o;const [x,y]=[light(over(v,b)),light(b)];
      found.push({words:words.trim().slice(0,50),off:!!e.closest(":disabled"),at:Math.floor((Math.max(x,y)+.05)/(Math.min(x,y)+.05)*100)/100})};
    /* The names of the files in the line are coloured by a layer over it, whose own letters are not to be seen: the ones that are read stand in the line, under that colour. */
    const layer=document.querySelector(".marks"),line=layer?.parentElement.querySelector("textarea");
    const named=e=>{const v=rgba(getComputedStyle(e).backgroundColor),b=ground(line),[x,y]=[over(rgba(getComputedStyle(line).color),b),b].map(o=>light(over(v,o)));
      found.push({words:e.innerText,off:line.disabled,at:Math.floor((Math.max(x,y)+.05)/(Math.min(x,y)+.05)*100)/100})};
    const w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);
    while(w.nextNode()){const e=w.currentNode.parentElement;if(layer?.contains(e)){if(e.tagName==="MARK")named(e);continue}if(w.currentNode.data.trim()&&e.checkVisibility({visibilityProperty:true})&&!e.closest("script,style,option"))add(e,w.currentNode.data)}
    for(const e of document.querySelectorAll("main input[type=text],main textarea"))e.value?add(e,e.value):e.placeholder&&add(e,e.placeholder,"::placeholder");
    return found}})()`;

let w;
try {
  w = await open(pictures);
  const h = hands(w);
  const c = colours(w, check);
  await c.early("the first start");
  await w.js(CONTRAST);
  // As if the window were in front: without it nothing shows that it has the keyboard.
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  let lowest = { at: 99 };
  let off = { at: 99 };
  let texts = 0;
  /** What is on the page now, in every look and theme. */
  async function read(name) {
    for (const [look, theme] of THEMES) {
      await c.choose(look, theme);
      const all = await w.js("contrasts()");
      texts += all.length;
      const on = all.filter((one) => !one.off);
      for (const one of on) if (one.at < lowest.at) lowest = { ...one, look, theme, name };
      for (const one of all) if (one.off && one.at < off.at) off = { ...one, look, theme, name };
      check(`${name}, ${look}, ${theme}: every one of ${on.length} texts at 4.5 to 1 or more`, on.filter((one) => one.at < 4.5), []);
      await w.picture(`${name}-${look}-${theme}`);
    }
  }
  /** Tab, or Shift+Tab with `back`, until the keyboard is on this. Nothing on the way may be without a
   * mark or out of sight. */
  const dim = [];
  async function reach(selector, back = false) {
    for (let i = 0; i < 80; i++) {
      await w.key("Tab", "Tab", 9, back ? 8 : 0);
      const at = await w.js(`(()=>{const e=document.activeElement;if(!e||e===document.body)return null;const s=getComputedStyle(e),b=e.getBoundingClientRect();
        const marked=s.outlineStyle!=="none"&&parseFloat(s.outlineWidth)>0||s.boxShadow!=="none"||e.matches("textarea");
        const top=document.elementFromPoint(b.x+b.width/2,b.y+b.height/2);
        return {is:e.dataset.do??e.id??e.tagName,here:e.matches(${q(selector)}),marked,seen:!!top&&(e.contains(top)||top.contains(e))}})()`);
      if (!at) continue;
      if (!at.marked || !at.seen) dim.push(`${at.is}${at.marked ? "" : " has no mark"}${at.seen ? "" : " is out of sight"}`);
      if (at.here) return true;
    }
    return false;
  }
  const enter = () => w.key("Enter", "Enter", 13);
  /** The names of this role, with what is said about each. */
  const of = async (role) => (await h.heard()).filter((n) => n.role === role);
  const unnamed = async () => (await h.heard()).filter((n) => ["button", "textbox", "radio", "checkbox", "combobox", "region", "form", "alertdialog", "group"].includes(n.role) && !n.name && n.role !== "group").map((n) => n.role);

  console.log("The question before the first start");
  await h.begin("trust");
  await h.appears("[data-is=trust]");
  await read("trust");
  const [asks] = await of("alertdialog");
  check("its title is the question, and what is said about it names the folder and what the „Да“ lets happen", [asks.name.startsWith("Да се пусне ли Claude Code в тази папка?"), asks.about.includes("Нов проект"), asks.about.includes("тръгват сами")], [true, true, true]);
  check("the state is said by itself", (await w.js(`document.querySelector("[data-is=state]").getAttribute("role")`)), "status");
  check("„Да“ is reached with Tab", await reach("[data-do=trust-yes]"));
  await h.able("[data-do=trust-yes]");
  await enter();
  await h.ready();
  check("after it the keyboard is where one writes", await w.js("document.activeElement.tagName"), "TEXTAREA");

  console.log("An answer");
  await h.begin("answer", "нареди плана");
  await h.last(2, "done");
  await h.press("details");
  await h.work();
  await h.appears(".list .did");
  await read("answer");
  await h.press("details");
  const words = (await of("StaticText")).map((n) => n.name);
  check("who speaks is heard before the words", [words[words.indexOf("нареди плана") - 1], words[words.indexOf("Първо ще погледна какво има в плана.") - 1]], ["Ти каза:", "Claude каза:"]);
  check("and is not on the screen", await w.js(`(()=>{const s=getComputedStyle(document.querySelector(".person"),"::before");return [s.position,s.width,s.clipPath]})()`), ["absolute", "1px", "inset(50%)"]);
  check("everything has a name", await unnamed(), []);

  console.log("A request");
  await h.begin("allow", "запиши файла");
  await h.appears("[data-request]");
  await w.js(`document.querySelector("[data-request] .raw").open=true`);
  await read("request");
  await w.js(`document.querySelector("[data-request] .raw").open=false`);
  check("the card is a place with the name of what it asks", (await of("region")).map((n) => n.name), ["Claude Code иска да промени файлове"]);
  const said = new Map((await of("button")).map((n) => [n.name, n.about]));
  check("each button says what it does", [said.get("Разреши"), said.get("Откажи"), said.has("Спри хода")], ["Само този път", "Claude Code продължава без това", true]);
  check("the field for the words says who reads them", (await of("textbox")).map((n) => n.name).filter((n) => n.startsWith("Ако откажеш")), ["Ако откажеш искането, можеш да кажеш защо. Claude чете думите ти:"]);
  await w.click(".write textarea");
  check("the words are reached with Shift+Tab", await reach("[data-do=words]", true));
  await w.type("по-късно");
  for (const name of ["cancel", "decline", "accept"]) check(`and then ${name}`, await reach(`[data-request] [data-do=${name}]`, true));
  check("„Откажи“ is reached with Tab too", await reach("[data-request] [data-do=decline]"));
  await w.key("Space", " ", 32);
  await h.last(3, "done");
  check("the space bar refuses, with the words", h.answers(3).map((a) => a.response.message), ["по-късно"]);
  await read("refused");

  console.log("A question");
  await h.begin("question", "питай ме");
  await h.appears("[data-question]");
  await w.click("[data-question] fieldset:nth-of-type(2) label:last-of-type input");
  await w.click("[data-question] input[type=text]");
  await w.type("Увод");
  await read("question");
  check("the questions are groups with their choices", [(await of("group")).filter((n) => n.name).map((n) => n.name.split(" ·")[0]), (await of("radio")).length], [["Цвят", "Части"], 7]);
  await h.press("refuse-question");
  await h.last(4, "done");
  await h.say("пак");
  await h.appears("[data-question]");
  check("the first question is reached with Shift+Tab", await reach("[data-question] fieldset:nth-of-type(1) input", true));
  await w.key("Space", " ", 32);
  await w.key("ArrowDown", "ArrowDown", 40);
  check("the arrows choose", await w.js("document.activeElement.checked"));
  const colour = await w.js("document.activeElement.value");
  check("the second with Tab", await reach("[data-question] fieldset:nth-of-type(2) input"));
  await w.key("Space", " ", 32);
  // The keyboard comes to „Друго“, which asks for words: the arrow goes on to a choice.
  await w.key("ArrowDown", "ArrowDown", 40);
  const part = await w.js("document.querySelector('[data-question] fieldset:nth-of-type(2) input:checked')?.value");
  check("and „Изпрати отговора“", await reach("[data-do=reply]"));
  await enter();
  await h.last(4, "done");
  check("the answers of the keyboard go back", [h.answers(4)[1].response.updatedInput.answers["Кой цвят?"], [h.answers(4)[1].response.updatedInput.answers["Кои части?"]].flat()], [colour, [part]]);

  console.log("The model, the commands and what waits");
  const model = await h.begin("model", "здравей");
  await h.last(model, "done");
  check("„Модел“ is reached with Tab", await reach("[data-do=model]"));
  await enter();
  await h.appears("[data-menu=model]");
  await read("model-menu");
  check("the choice is a group of radio buttons with a name", [(await of("radiogroup")).map((n) => n.name), (await of("radio")).length], [["Модел"], 2]);
  await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("ArrowDown", "ArrowDown", 40);
  check("the arrows go to the field for another name", await w.js("document.activeElement.dataset.do"), "other-model");
  await w.key("Escape", "Escape", 27);
  check("Esc closes the menu and gives the keyboard back to the line", [await h.has("[data-menu=model]"), await w.js("document.activeElement.tagName")], [false, "TEXTAREA"]);
  check("„Усилие“ is reached with Tab", await reach("[data-do=effort]"));
  await enter();
  await h.appears("[data-menu=effort]");
  await read("effort-menu");
  await w.key("Escape", "Escape", 27);
  check("„Картина…“ is reached with Tab", await reach("[data-do=picture]"));
  await w.click(".write textarea");
  await w.type("/");
  await h.appears("[data-is=commands-list]");
  await w.key("ArrowDown", "ArrowDown", 40);
  await w.key("ArrowDown", "ArrowDown", 40);
  await read("commands");
  check("which command is chosen is said by itself", [(await of("StaticText")).map((n) => n.name).filter((one) => one.startsWith("Команди:")), await w.js(`document.querySelector(".heard").getAttribute("role")`)], [["Команди: 5. Избрана е /login, за терминал. Sign in"], "status"]);
  check("the keyboard stays in the line", await w.js("document.activeElement.tagName"), "TEXTAREA");
  await w.key("Tab", "Tab", 9);
  check("Tab puts the command in the line", await h.value(), "/login ");
  await h.appears("[data-is=terminal-only]");
  await read("terminal-only");
  const waits = await h.begin("steady", "работи");
  await h.reads("още");
  await w.type("после");
  await w.key("Enter", "Enter", 13, 2);
  await h.reads("На опашка", "[data-is=queue]");
  await h.press("stop");
  await h.last(waits, "interrupted");
  await read("queue");
  check("„Изпрати сега“ is reached with Shift+Tab", await reach("[data-do=queue-now]", true));

  console.log("Who approves");
  const who = await h.begin("who", "works");
  await h.appears("[data-request]");
  await h.press("accept");
  await h.last(who, "done");
  const line = `(()=>{const e=document.querySelector("[data-do=who] b"),s=getComputedStyle(e);return [e.innerText,s.color,getComputedStyle(e.closest("button")).color]})()`;
  const usual = {};
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    usual[look + theme] = await w.js(line);
  }
  check("„Разрешава“ is reached with Tab", await reach("[data-do=who]"));
  await enter();
  await h.appears("[data-menu=who]");
  await read("who-menu");
  check("it is a group of two radio buttons with a name, and the person is chosen", [(await of("radiogroup")).map((n) => n.name), (await of("radio")).map((n) => n.checked)], [["Кой разрешава"], ["true", "false"]]);
  await w.key("ArrowDown", "ArrowDown", 40);
  await enter();
  await h.reads("Разрешава: Claude сам", "[data-do=who]");
  check("with the arrows and Enter it is changed, and the keyboard is where one writes", await w.js("document.activeElement.tagName"), "TEXTAREA");
  await h.ready();
  await h.say("blocked");
  await h.appears("[data-is=blocked]");
  await h.ready();
  await read("by-itself");
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    const [words, colour, beside] = await w.js(line);
    check(`${look}, ${theme}: „Claude сам“ has another colour than „ти“ and than the button`, [words, colour !== usual[look + theme][1], colour !== beside], ["Claude сам", true, true]);
  }
  await h.begin("whomodel", "здравей");
  await h.ready();
  await h.press("who");
  await w.click('[data-who="claude"]');
  await h.reads("Claude сам", "[data-do=who]");
  await h.ready();
  await h.say("/model haiku");
  await h.appears("[data-problem=mode]");
  await h.able("[data-do=who-person]");
  await read("who-left");
  check("the two answers of the card are reached with Shift+Tab", [await reach("[data-do=who-claude]", true), await reach("[data-do=who-person]", true)], [true, true]);

  console.log("A picture, a file, and a terminal");
  const file = await h.begin("words", "");
  await h.draw("градина.png");
  await h.paste("градина.png");
  await h.appears(".pictures li");
  await w.click(".write textarea");
  await w.type("виж @план");
  await h.listed("план");
  await enter();
  await h.appears("[data-is=reads]");
  await read("picture-and-file");
  await enter();
  await h.last(file, "done");
  await read("picture-sent");
  await w.click("#terminal");
  await h.appears("[data-is=in-terminal]");
  await read("in-terminal");
  await w.click("#terminal");
  await h.goes("[data-is=in-terminal]");
  await read("back");
  check("„Продължи“ is reached with Shift+Tab", await reach("[data-do=go-on]", true));
  await enter();
  await h.ready();
  await h.reads("върна разговора");
  await read("went-on");

  console.log("What goes wrong");
  for (const [play, how] of [["fail", "failed"], ["login", "failed"], ["crash", "lost"], ["strange", "done"], ["helper", "done"], ["near", "done"], ["reached", "failed"]]) {
    const n = await h.begin(play, "опитай");
    await h.last(n, how);
    await read(play);
  }
  const odd = await h.begin("odd", "нещо ново");
  await h.appears("[data-do=cannot]");
  await read("odd");
  check("„Кажи му, че тук няма отговор“ is reached with Shift+Tab", await reach("[data-do=cannot]", true));
  await enter();
  await h.last(odd, "done");
  await h.begin("mode", "работи");
  await h.appears("[data-problem=mode]");
  await read("mode");
  await h.begin("missing");
  await h.appears("[data-is=missing]");
  await read("missing");

  console.log("What the window decides");
  await w.click("#own");
  await w.click("#confirmed");
  const another = await h.begin("another");
  await h.appears("[data-problem=account]");
  await read("account");
  check("the reason is said by itself", await w.js(`document.querySelector("[data-problem=account]").getAttribute("role")`), "alert");
  check("the button of the start is reached with Shift+Tab", await reach("[data-do=go-on]", true));
  await w.click("#confirmed");
  await h.press("go-on");
  await h.ready();
  await h.say("първият");
  await h.last(another, "done");
  await w.click("#terminal");
  await h.appears("[data-is=in-terminal]");
  await w.click("#terminal");
  await h.appears("[data-is=unseen]");
  await read("another");
  await w.click("#own");

  console.log("The stop and the end with the keyboard");
  const long = await h.begin("long", "разкажи");
  await h.reads("more");
  check("„Спри хода“ is reached with Tab", await reach(".write [data-do=stop]"));
  await enter();
  await h.last(long, "interrupted");
  check("the turn is stopped", h.stops(long), 1);
  await h.ready();
  check("„Спри процеса“ is reached with Shift+Tab", await reach("[data-do=end]", true));
  await enter();
  await h.appears("[data-do=end-yes]");
  check("and its „Спри процеса“ with Tab", await reach("[data-do=end-yes]"));
  await enter();
  await h.state("Спрян оттук");
  check("and „Нов разговор“ with Shift+Tab", await reach("[data-do=fresh]", true));
  await enter();
  await h.ready();

  console.log("The smallest window");
  const small = await h.begin("allow", "запиши файла");
  await h.appears("[data-request]");
  await h.only(small);
  await w.send("Emulation.setDeviceMetricsOverride", { width: 480, height: 420, deviceScaleFactor: 1, mobile: false });
  await h.able("[data-do=accept]");
  await w.until(`(()=>{const b=document.querySelector("[data-do=accept]").getBoundingClientRect();return b.top>=0&&b.bottom<=innerHeight})()`);
  check("„Разреши“ and „Откажи“ are in sight", await w.js(`["accept","decline"].every(n=>{const e=document.querySelector("[data-request] [data-do="+n+"]"),b=e.getBoundingClientRect();return e.contains(document.elementFromPoint(b.x+b.width/2,b.y+b.height/2))})`));
  await w.picture("small");
  check("nothing is wider than the window", await w.js(`document.documentElement.scrollWidth<=innerWidth?[]:[...document.querySelectorAll("body *")].filter(e=>e.getBoundingClientRect().right>innerWidth).map(e=>e.localName+"."+(e.dataset.do??e.id??""))`), []);
  await w.send("Emulation.clearDeviceMetricsOverride");

  check("nothing that took the keyboard was without a mark or out of sight", [...new Set(dim)], []);
  check("no error on the page", w.problems, []);
  console.log(`${texts} texts were measured. The lowest: ${q(lowest)}`);
  console.log(`Of what is switched off the lowest: ${q(off)}`);
  await w.close();
} catch (e) {
  count.failed++;
  console.error("FAIL", e.message);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
console.log(count.failed ? `${count.failed} of ${count.all} failed` : `all ${count.all} passed`);
process.exit(count.failed ? 1 : 0);
