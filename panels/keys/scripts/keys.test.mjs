// The rules of the keys, without a page.
import assert from "node:assert/strict";
import test from "node:test";
import { faultsOfList, hush, keyOf, keysOf, listen, refusal, words } from "../src/keys.ts";

const TREE = { panel: "tree", words: "в дървото" };
const GROUPS = { panel: "projects", words: "в списъка с проекти" };
const LIST = [
  { id: "new", words: "Нова сесия", group: "Сесии", first: "Ctrl+Shift+KeyN", where: "everywhere" },
  { id: "next", words: "Следващ таб", group: "Прозорец", first: "Ctrl+Tab", where: "everywhere" },
  { id: "quick", words: "Бърз избор на проект", group: "Прозорец", first: "Ctrl+KeyK", where: "outside-terminal" },
  { id: "save", words: "Запиши файла", group: "Файлове", first: "Ctrl+KeyS", where: "outside-terminal" },
  { id: "rename-file", words: "Преименувай файл", group: "Файлове", first: "F2", where: TREE },
  { id: "rename-group", words: "Преименувай група", group: "Проекти", first: "F2", where: GROUPS },
  { id: "bare", words: "Без клавиш", group: "Файлове", first: null, where: "outside-terminal" },
];
/** A press as the page tells of it. `held`: "c", "s", "a", "w" for Ctrl, Shift, Alt, Windows; "g" is the right Alt that writes signs. */
const press = (code, held = "", more = {}) => ({
  code,
  key: "?",
  repeat: false,
  ctrlKey: held.includes("c"),
  shiftKey: held.includes("s"),
  altKey: held.includes("a"),
  metaKey: held.includes("w"),
  getModifierState: (what) => what === "AltGraph" && held.includes("g"),
  ...more,
});
const OUT = { terminal: false };
const IN = { terminal: true };
const start = () => keysOf(LIST, {});
/** As the caller does it: kept as text, and read again. */
const kept = (value) => JSON.parse(JSON.stringify(value));

// ---------------------------------------------------------------- a key by its place
test("a key is told by its place, whatever letter it writes", () => {
  assert.equal(keyOf(press("KeyN", "cs", { key: "N" })), "Ctrl+Shift+KeyN");
  assert.equal(keyOf(press("KeyN", "cs", { key: "Х" })), "Ctrl+Shift+KeyN");
  assert.equal(start().find(press("KeyN", "cs", { key: "Х" }), OUT), "new");
  // The place that writes N in another layout is another key.
  assert.equal(start().find(press("KeyG", "cs", { key: "N" }), OUT), undefined);
});

test("a held key alone, a lock and a key without a place are no key yet", () => {
  for (const code of ["ControlLeft", "ShiftRight", "AltLeft", "MetaLeft", "CapsLock", "NumLock", "ScrollLock", "", "Unidentified"]) assert.equal(keyOf(press(code, "c")), undefined, code);
});

test("the right Alt that writes signs is never a command", () => {
  const keys = keysOf([{ ...LIST[2], first: "Ctrl+Alt+KeyE" }], {});
  assert.equal(keys.find(press("KeyE", "ca"), OUT), "quick");
  assert.equal(keys.find(press("KeyE", "cag"), OUT), undefined);
  assert.equal(keys.find(press("KeyE", "g"), OUT), undefined);
});

test("the words of every kind of key", () => {
  for (const [key, shown] of [
    ["Ctrl+Shift+KeyN", "Ctrl+Shift+N"],
    ["Ctrl+Shift+Alt+Digit7", "Ctrl+Shift+Alt+7"],
    ["Ctrl+Minus", "Ctrl+-"],
    ["Ctrl+Equal", "Ctrl+="],
    ["Ctrl+Backquote", "Ctrl+`"],
    ["Ctrl+BracketLeft", "Ctrl+["],
    ["Ctrl+Semicolon", "Ctrl+;"],
    ["Alt+IntlBackslash", "Alt+\\ (до левия Shift)"],
    ["F12", "F12"],
    ["Shift+F5", "Shift+F5"],
    ["Ctrl+Shift+ArrowUp", "Ctrl+Shift+↑"],
    ["Ctrl+ArrowLeft", "Ctrl+←"],
    ["Ctrl+Numpad1", "Ctrl+Num 1"],
    ["Ctrl+NumpadAdd", "Ctrl+Num +"],
    ["Ctrl+NumpadEnter", "Ctrl+Num Enter"],
    ["Ctrl+PageDown", "Ctrl+PgDn"],
    ["Ctrl+Space", "Ctrl+Space"],
    ["Delete", "Delete"],
    ["Win+KeyE", "Win+E"],
  ])
    assert.equal(words(key), shown, key);
});

// ---------------------------------------------------------------- which command
test("where a command works", () => {
  const keys = start();
  assert.equal(keys.find(press("KeyN", "cs"), IN), "new");
  assert.equal(keys.find(press("KeyK", "c"), OUT), "quick");
  assert.equal(keys.find(press("KeyK", "c"), IN), undefined);
  assert.equal(keys.find(press("F2"), OUT), undefined);
  assert.equal(keys.find(press("F2"), { terminal: false, panel: "tree" }), "rename-file");
  assert.equal(keys.find(press("F2"), { terminal: false, panel: "projects" }), "rename-group");
  assert.equal(keys.find(press("F2"), { terminal: true, panel: "tree" }), undefined);
  assert.equal(keys.find(press("KeyK", "c"), { terminal: false, panel: "tree" }), "quick");
});

test("+, - and 0 are the same in both places, and the 0 that is Insert is not", () => {
  const list = [["up", "Equal"], ["down", "Minus"], ["back", "Digit0"]].map(([id, code]) => ({ id, words: id, group: "Прозорец", first: `Ctrl+${code}`, where: "everywhere" }));
  const keys = keysOf(list, {});
  const lock = { getModifierState: (what) => what === "NumLock" };
  // By the place on the keyboard: in the Bulgarian layout these keys write other signs.
  for (const [id, ...presses] of [
    ["up", press("Equal", "c", { key: "." }), press("Equal", "cs", { key: "+" }), press("NumpadAdd", "c")],
    ["down", press("Minus", "c"), press("NumpadSubtract", "c")],
    ["back", press("Digit0", "c"), press("Numpad0", "c", lock)],
  ])
    for (const one of presses) assert.equal(keys.find(one, IN), id, one.code);
  // It copies.
  assert.equal(keys.find(press("Numpad0", "c", { key: "Insert" }), IN), undefined);
  // Ctrl+_ is a key of the program in the terminal.
  assert.equal(keys.find(press("Minus", "cs"), IN), undefined);
  assert.equal(keysOf([...list, LIST[0]], { [LIST[0].id]: "Ctrl+NumpadAdd" }).find(press("NumpadAdd", "c"), IN), LIST[0].id);
});

test("the Enter of the number pad is Enter, until a command has it for itself", () => {
  const list = [...LIST, { id: "queue", words: "На опашка", group: "Разговори", first: "Ctrl+Enter", where: { panel: "talk", words: "в разговор" } }];
  const [talk, pad] = [{ terminal: false, panel: "talk" }, press("NumpadEnter", "c")];
  assert.equal(keysOf(list, {}).find(pad, talk), "queue");
  assert.equal(keysOf(list, { save: "Ctrl+NumpadEnter" }).find(pad, talk), "save");
  assert.equal(keysOf(list, { save: "Ctrl+NumpadEnter" }).find(press("Enter", "c"), talk), "queue");
});

test("one more held key is another key", () => {
  const keys = start();
  for (const held of ["", "s", "cs", "ca", "cw"]) assert.equal(keys.find(press("KeyK", held), OUT), undefined, held);
});

test("while the page waits for a key no command is heard, nor while that key is still down", () => {
  const keys = start();
  listen(true);
  assert.equal(keys.find(press("KeyN", "cs"), OUT), undefined);
  hush("KeyN");
  listen(false);
  assert.equal(keys.find(press("KeyN", "cs", { repeat: true }), OUT), undefined);
  assert.equal(keys.find(press("KeyN", "cs"), OUT), "new");
  assert.equal(keys.find(press("KeyN", "cs", { repeat: true }), OUT), "new");
});

// ---------------------------------------------------------------- what is refused
const KINDS = ["everywhere", "outside-terminal", TREE];

test("a key without Ctrl and Alt is refused, the function keys apart", () => {
  for (const where of KINDS) {
    for (const key of ["KeyA", "Shift+KeyA", "Digit1", "Space", "Enter", "Delete", "ArrowUp", "Shift+Tab", "Numpad5"]) assert.match(refusal(key, where) ?? "", /Ctrl или Alt/, key);
    for (const key of ["F1", "F5", "Shift+F12"]) assert.equal(refusal(key, where), undefined, key);
  }
});

test("what Windows and the window keep is refused everywhere", () => {
  for (const where of KINDS)
    for (const key of ["Alt+F4", "Alt+Tab", "Shift+Alt+Tab", "Ctrl+Alt+Tab", "Alt+Space", "Alt+Escape", "Ctrl+Escape", "Ctrl+Shift+Escape", "Ctrl+Alt+Delete", "Win+KeyE", "Ctrl+Win+KeyD", "PrintScreen", "Alt+PrintScreen", "Shift+F10", "Alt+Numpad4"])
      assert.ok((refusal(key, where) ?? "").length > 20, key);
});

test("the keys of writing are refused everywhere", () => {
  for (const where of KINDS)
    for (const key of ["Ctrl+KeyC", "Ctrl+KeyV", "Ctrl+KeyX", "Ctrl+KeyZ", "Ctrl+KeyY", "Ctrl+KeyA", "Ctrl+Insert", "Ctrl+ArrowLeft", "Ctrl+Shift+ArrowRight", "Ctrl+Home", "Ctrl+Backspace", "Ctrl+Delete"])
      assert.ok(refusal(key, where), key);
});

test("a command that works over a text does not get what the editor needs", () => {
  for (const key of ["Ctrl+KeyF", "F3", "Shift+F3", "Ctrl+BracketLeft", "Ctrl+BracketRight", "Alt+ArrowUp", "Alt+ArrowDown"]) {
    assert.match(refusal(key, "outside-terminal") ?? "", /редактор/, key);
    assert.ok(refusal(key, "everywhere"), key);
    assert.equal(refusal(key, TREE), undefined, "the keyboard is in no text there");
  }
  // Others that it has too are for the user to give: the window hears them before it.
  for (const key of ["Ctrl+KeyD", "Ctrl+KeyG", "Ctrl+Shift+KeyG", "Ctrl+Slash", "Ctrl+Enter"]) assert.equal(refusal(key, "outside-terminal"), undefined, key);
});

test("a command that works in a terminal does not get what a program there needs", () => {
  for (const key of ["Ctrl+KeyC", "Ctrl+KeyV", "Ctrl+Insert", "Ctrl+Shift+KeyC", "Ctrl+Shift+KeyV", "Ctrl+KeyD", "Ctrl+KeyR", "Ctrl+BracketLeft", "Ctrl+Space", "Alt+KeyV", "Shift+Alt+KeyV", "Alt+Digit3", "Alt+Period", "Alt+Backspace", "Alt+ArrowUp", "Alt+Enter", "Ctrl+Alt+KeyE"])
    assert.match(refusal(key, "everywhere") ?? "", /терминал|копира|поставя/, key);
  for (const key of ["Ctrl+Shift+KeyV", "Ctrl+KeyD", "Alt+KeyV", "Alt+Period", "Ctrl+Alt+KeyE"])
    for (const where of ["outside-terminal", TREE]) assert.equal(refusal(key, where), undefined, key);
  for (const key of ["Ctrl+Tab", "Ctrl+Shift+Tab", "Ctrl+Shift+KeyT", "Ctrl+Shift+Digit1", "Ctrl+PageDown", "Ctrl+Digit1"]) assert.equal(refusal(key, "everywhere"), undefined, key);
});

test("the first key of a command is always its own to have", () => {
  const list = [{ id: "del", words: "Изтрий", group: "Файлове", first: "Delete", where: TREE }];
  assert.deepEqual(keysOf(list, {}).try("del", "Delete"), {});
  assert.ok(keysOf(list, {}).try("del", "Backspace").refused);
});

// ---------------------------------------------------------------- two commands, one key
test("a key of another command is told, and taken only by a second word", () => {
  const keys = start();
  assert.deepEqual(keys.try("save", "Ctrl+KeyK"), { taken: ["quick"] });
  const after = keysOf(LIST, kept(keys.give("save", "Ctrl+KeyK")));
  assert.equal(after.key("save"), "Ctrl+KeyK");
  assert.equal(after.key("quick"), null);
  assert.equal(after.find(press("KeyK", "c"), OUT), "save");
  assert.equal(after.find(press("KeyS", "c"), OUT), undefined);
});

test("a free key and the key that it has already ask nothing", () => {
  assert.deepEqual(start().try("new", "Ctrl+Shift+KeyT"), {});
  assert.deepEqual(start().try("new", "Ctrl+Shift+KeyN"), {});
});

test("two panels may share a key, and a panel and the window may not", () => {
  const keys = start();
  assert.equal(keys.key("rename-file"), keys.key("rename-group"));
  assert.deepEqual(keys.try("rename-group", "Ctrl+KeyS"), { taken: ["save"] });
  assert.deepEqual(keys.try("save", "F2"), { taken: ["rename-file", "rename-group"] });
  assert.deepEqual(keys.try("new", "F2"), { taken: ["rename-file", "rename-group"] });
});

test("no two commands ever share a key in one place, whatever is given and taken", () => {
  let value = {};
  let dice = 7;
  const next = (n) => (dice = (dice * 48271) % 2147483647) % n;
  const pool = ["Ctrl+Shift+KeyT", "Ctrl+KeyK", "F2", "F5", "Ctrl+KeyS", "Ctrl+Tab", null];
  for (let i = 0; i < 3000; i++) {
    const keys = keysOf(LIST, value);
    const { id, where } = LIST[next(LIST.length)];
    const key = pool[next(pool.length)];
    value = kept(next(5) ? (key && refusal(key, where) ? value : keys.give(id, key)) : keys.give(id, LIST.find((c) => c.id === id).first));
    const now = keysOf(LIST, value);
    for (const place of [IN, OUT, { terminal: false, panel: "tree" }, { terminal: false, panel: "projects" }]) {
      const works = LIST.filter((c) => c.where === "everywhere" || (!place.terminal && (c.where === "outside-terminal" || c.where.panel === place.panel)));
      const has = works.map((c) => now.key(c.id)).filter(Boolean);
      assert.equal(new Set(has).size, has.length, JSON.stringify([value, has]));
    }
    // A value holds only what differs from the start.
    for (const [one, given] of Object.entries(value)) assert.notEqual(given, LIST.find((c) => c.id === one).first);
  }
});

// ---------------------------------------------------------------- the value that the caller keeps
test("the value holds only what differs, and brings the change back", () => {
  const value = start().give("new", "Ctrl+Shift+KeyT");
  assert.deepEqual(value, { new: "Ctrl+Shift+KeyT" });
  const again = keysOf(LIST, kept(value));
  assert.equal(again.find(press("KeyT", "cs", { key: "Т" }), IN), "new");
  assert.equal(again.find(press("KeyN", "cs"), IN), undefined);
  assert.deepEqual(again.give("new", "Ctrl+Shift+KeyN"), {});
});

test("a key that was taken off stays off", () => {
  const value = kept(start().give("quick", null));
  assert.deepEqual(value, { quick: null });
  assert.equal(keysOf(LIST, value).key("quick"), null);
  assert.deepEqual(keysOf(LIST, value).give("bare", null), { quick: null });
});

test("a command that is gone: its key is free, and its line stays in the value", () => {
  const keys = keysOf(LIST, { old: "Ctrl+Shift+KeyT", quick: null });
  assert.deepEqual(keys.try("new", "Ctrl+Shift+KeyT"), {});
  assert.deepEqual(keys.give("new", "Ctrl+Shift+KeyT"), { old: "Ctrl+Shift+KeyT", quick: null, new: "Ctrl+Shift+KeyT" });
});

test("a new command whose first key a change has taken: the change stays, and it is said", () => {
  const list = [{ id: "table", words: "Маса", group: "Прозорец", first: "Ctrl+Shift+KeyT", where: "everywhere" }, ...LIST];
  const keys = keysOf(list, { new: "Ctrl+Shift+KeyT" });
  assert.equal(keys.find(press("KeyT", "cs"), OUT), "new");
  assert.equal(keys.key("table"), null);
  assert.deepEqual(keys.missing("table"), { key: "Ctrl+Shift+KeyT", has: ["new"] });
  // It gets it as soon as the key is free.
  assert.equal(keysOf(list, keys.give("new", "Ctrl+Shift+KeyN")).key("table"), "Ctrl+Shift+KeyT");
});

test("a kept key that is refused by now is not used, and it is said", () => {
  const keys = keysOf(LIST, { new: "Ctrl+KeyC" });
  assert.equal(keys.find(press("KeyC", "c"), IN), undefined);
  assert.equal(keys.key("new"), "Ctrl+Shift+KeyN");
  assert.equal(keys.missing("new").key, "Ctrl+KeyC");
  assert.ok(keys.missing("new").why);
});

test("two kept keys that meet: one has it, the other says who, and a later change does not wake it", () => {
  const keys = keysOf(LIST, { new: "F5", save: "F5" });
  assert.equal(keys.key("new"), "F5");
  assert.equal(keys.key("save"), null);
  assert.deepEqual(keys.missing("save"), { key: "F5", has: ["new"] });
  // „bare“ stands after „save“ in the list, so a line of „save“ that stayed would win over it.
  const value = kept(keys.give("bare", "F5"));
  assert.deepEqual(value, { new: null, save: null, bare: "F5" });
  const after = keysOf(LIST, value);
  assert.equal(after.key("bare"), "F5");
  assert.equal(after.key("save"), null);
  assert.equal(after.key("new"), null);
});

test("a value that is broken does not break the keys", () => {
  for (const value of [null, undefined, 7, "x", [], { new: 5 }, { new: "KeyN+Ctrl" }, { new: "" }, { new: {} }, { __proto__: null, new: "Ctrl+Shift+Nothing" }]) {
    const keys = keysOf(LIST, value);
    assert.equal(keys.key("new"), "Ctrl+Shift+KeyN", JSON.stringify(value));
    assert.equal(keys.differs, 0);
  }
});

// ---------------------------------------------------------------- the returns
test("the first key comes back, also from another command", () => {
  const value = start().give("save", "Ctrl+KeyK");
  const keys = keysOf(LIST, value);
  assert.equal(keys.changed("quick"), true);
  assert.equal(keys.changed("new"), false);
  assert.deepEqual(keys.try("quick", "Ctrl+KeyK"), { taken: ["save"] });
  const back = keysOf(LIST, keys.give("quick", "Ctrl+KeyK"));
  assert.equal(back.key("quick"), "Ctrl+KeyK");
  assert.equal(back.key("save"), null);
});

test("how many keys the return of all will change", () => {
  assert.equal(start().differs, 0);
  assert.equal(keysOf(LIST, { new: "F5" }).differs, 1);
  assert.equal(keysOf(LIST, start().give("save", "Ctrl+KeyK")).differs, 2);
  assert.equal(keysOf(LIST, { gone: "F5" }).differs, 0);
});

// ---------------------------------------------------------------- words for a title
test("a title follows the change", () => {
  assert.equal(start().title("new"), "Нова сесия (Ctrl+Shift+N)");
  assert.equal(start().title("new", "Нова сесия с Codex"), "Нова сесия с Codex (Ctrl+Shift+N)");
  assert.equal(keysOf(LIST, { new: "Ctrl+Shift+KeyT" }).title("new"), "Нова сесия (Ctrl+Shift+T)");
  assert.equal(keysOf(LIST, { new: null }).title("new"), "Нова сесия");
  assert.equal(keysOf(LIST, { new: null }).shown("new"), "");
  assert.equal(start().shown("new"), "Ctrl+Shift+N");
});

test("the key for aria-keyshortcuts", () => {
  assert.equal(start().aria("new"), "Control+Shift+N");
  assert.equal(start().aria("bare"), undefined);
});

// ---------------------------------------------------------------- the search
test("found by words and by a key", () => {
  const found = (text, key) => start().search(text, key).map((c) => c.id);
  assert.equal(found("").length, LIST.length);
  assert.deepEqual(found("нова"), ["new"]);
  assert.deepEqual(found("ФАЙЛ преименувай"), ["rename-file"]);
  assert.deepEqual(found("прозорец"), ["next", "quick"]);
  assert.deepEqual(found("ctrl+shift+n"), ["new"]);
  assert.deepEqual(found("Ctrl + K"), ["quick"]);
  assert.deepEqual(found("shift n"), ["new"]);
  assert.deepEqual(found("няма такава"), []);
  assert.deepEqual(found("", "F2"), ["rename-file", "rename-group"]);
  assert.deepEqual(found("група", "F2"), ["rename-group"]);
  assert.deepEqual(found("", "F9"), []);
});

// ---------------------------------------------------------------- the list itself
test("a list with a fault in it is told to whoever writes it", () => {
  assert.deepEqual(faultsOfList(LIST), []);
  const more = (c) => faultsOfList([...LIST, { id: "x", words: "Друга", group: "Файлове", first: null, where: "everywhere", ...c }]);
  assert.match(more({ id: "new" })[0], /new.*twice/);
  assert.match(more({ first: "Ctrl+KeyK" })[0], /x.*quick/);
  assert.match(more({ first: "Ctrl+N" })[0], /not a key/);
  assert.match(more({ first: "Shift+Ctrl+KeyN" })[0], /not a key/);
});

test("a call with two hundred commands is far under a frame", () => {
  const codes = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"].map((l) => `Key${l}`).concat([..."0123456789"].map((d) => `Digit${d}`));
  const mods = ["Ctrl+Shift", "Ctrl+Alt", "Ctrl+Shift+Alt", "Alt", "Ctrl", "Shift+Alt"];
  const many = mods.flatMap((m) => codes.map((c) => `${m}+${c}`)).slice(0, 200).map((first, i) => ({ id: `c${i}`, words: `Команда ${i}`, group: "Много", first, where: "outside-terminal" }));
  const keys = keysOf(many, {});
  const events = [press("KeyA", "cs"), press("KeyA"), press("Digit9", "ca"), press("KeyZ", "c"), press("ControlLeft", "c")];
  const times = 200_000;
  let heard = 0;
  const from = performance.now();
  for (let i = 0; i < times; i++) if (keys.find(events[i % events.length], OUT)) heard++;
  const each = ((performance.now() - from) * 1000) / times;
  assert.equal(heard, (times / 5) * 3);
  console.log(`one call with ${many.length} commands: ${each.toFixed(2)} microseconds`);
  assert.ok(each < 50, `${each} microseconds`);
});
