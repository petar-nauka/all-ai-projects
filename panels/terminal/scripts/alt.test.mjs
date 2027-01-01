// Alt and a key, as the console of Windows is told: `npm test`. No window and no program here;
// `npm run trial:keys` does the same in the window.
import assert from "node:assert/strict";
import { test } from "node:test";
import { altKey, ESC } from "../src/alt.ts";

/** What Windows itself says for these keys with Alt and its English layout (00000409): the number of
 * the key, its place, its character. Asked with ToUnicodeEx on 2026-12-28, build 26300, without a
 * change of the layout. */
const WINDOWS = {
  alone: "65;30;97 66;48;98 67;46;99 68;32;100 69;18;101 70;33;102 71;34;103 72;35;104 73;23;105 74;36;106 75;37;107 76;38;108 77;50;109 78;49;110 79;24;111 80;25;112 81;16;113 82;19;114 83;31;115 84;20;116 85;22;117 86;47;118 87;17;119 88;45;120 89;21;121 90;44;122 48;11;48 49;2;49 50;3;50 51;4;51 52;5;52 53;6;53 54;7;54 55;8;55 56;9;56 57;10;57 8;14;8 186;39;59 187;13;61 188;51;44 189;12;45 190;52;46 191;53;47 192;41;96 219;26;91 220;43;92 221;27;93 222;40;39",
  shift: "65;30;65 66;48;66 67;46;67 68;32;68 69;18;69 70;33;70 71;34;71 72;35;72 73;23;73 74;36;74 75;37;75 76;38;76 77;50;77 78;49;78 79;24;79 80;25;80 81;16;81 82;19;82 83;31;83 84;20;84 85;22;85 86;47;86 87;17;87 88;45;88 89;21;89 90;44;90 48;11;41 49;2;33 50;3;64 51;4;35 52;5;36 53;6;37 54;7;94 55;8;38 56;9;42 57;10;40 8;14;8 186;39;58 187;13;43 188;51;60 189;12;95 190;52;62 191;53;63 192;41;126 219;26;123 220;43;124 221;27;125 222;40;34",
};
const key = (keyCode, held = {}) => ({
  keyCode, altKey: true, ctrlKey: false, metaKey: false, shiftKey: false, getModifierState: () => false, ...held,
});

for (const [name, shiftKey, state] of [["alone", false, 2], ["shift", true, 18]])
  test(`each key is told as Windows has it with an English layout, ${name}`, () => {
    for (const one of WINDOWS[name].split(" "))
      assert.equal(altKey(key(Number.parseInt(one), { shiftKey })), `\x1b[${one};1;${state};1_\x1b[${one};0;${state};1_`);
  });

test("the right Alt, Ctrl with Alt, and a key without Alt are left alone", () => {
  for (const held of [{ altKey: false }, { ctrlKey: true }, { metaKey: true }, { getModifierState: (name) => name === "AltGraph" }])
    for (const keyCode of [66, 69, 49, 8, 188]) assert.equal(altKey(key(keyCode, held)), undefined);
});

test("so are the other keys: Tab, Enter, Esc, space, arrows, the number pad, F4", () => {
  for (const keyCode of [0, 9, 13, 18, 27, 32, 37, 38, 39, 40, 46, 96, 97, 105, 115, 193, 226, 229])
    assert.equal(altKey(key(keyCode)), undefined, `${keyCode}`);
});

test("Esc is told in the same form: after one key in it the console holds a lone ESC back", () => {
  assert.equal(ESC, "\x1b[27;1;27;1;0;1_\x1b[27;1;27;0;0;1_");
});
