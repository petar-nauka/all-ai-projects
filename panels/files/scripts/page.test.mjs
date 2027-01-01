// What a page may name, without a window: `npm test`. What the page itself may do is tried in the
// trial window, part "pages".
import assert from "node:assert/strict";
import { test } from "node:test";
import { dress, fromData, named } from "../src/style.ts";
import { isDrawing, isPage, isPicture } from "../src/paths.ts";

const here = (link) => (link.startsWith("http") ? null : `blob:${link}`);

test("a picture of a style gets another address, in all three ways of writing it", () => {
  const css = `a{background:url(а.png)} b{background:url( "б в.png" ) no-repeat} c{background:URL('г.png')}`;
  assert.deepEqual(named(css), ["а.png", "б в.png", "г.png"]);
  assert.equal(dress(css, here), `a{background:url("blob:а.png")} b{background:url("blob:б в.png") no-repeat} c{background:url("blob:г.png")}`);
});

test("one that is not given leaves no address", () => {
  const css = `a{background:red url(http://a.invalid/1.png)} @font-face{src:url("http://a.invalid/f.woff")}`;
  assert.equal(dress(css, here), "a{background:red none} @font-face{src:none}");
});

test("a style that calls for another one does not", () => {
  for (const ask of ['@import "http://a.invalid/a.css";', "@import url(http://a.invalid/a.css) screen;", "@IMPORT 'б.css'", '@import url("http://a.invalid/a;b.css");'])
    assert.equal(dress(`${ask} p{color:red}`, here).includes("invalid"), false, ask);
  assert.equal(dress('@import "б.css"; p{color:red}', here).trim(), "p{color:red}");
});

test("what points inside the page stays", () => {
  const css = "path{fill:url(#преливка);clip-path:url('#c')}";
  assert.deepEqual([named(css), dress(css, here)], [[], css]);
});

test("a picture written in the address itself", () => {
  const png = fromData("data:image/png;base64,iVBORw0KGgo=");
  assert.deepEqual([png.svg, [...png.bytes]], [false, [137, 80, 78, 71, 13, 10, 26, 10]]);
  const svg = fromData("data:image/svg+xml;charset=utf-8,%3Csvg%3E%D0%B6</svg>");
  assert.deepEqual([svg.svg, new TextDecoder().decode(svg.bytes)], [true, "<svg>ж</svg>"]);
  assert.equal(fromData(`data:image/svg+xml;base64,${btoa("<svg/>")}`).svg, true);
  for (const link of ["data:text/html,<b>", "data:text/html;base64,PGI+", "data:image/png;base64,***", "data:image/svg+xml,%", "data:,а", "а.png"]) assert.equal(fromData(link), null, link);
});

test("which files are shown as what", () => {
  const kinds = (name) => [isPicture(name), isDrawing(name), isPage(name)].indexOf(true);
  for (const name of ["а.png", "Снимки/Б.JPG", "а.jpeg", "а.gif", "а.webp", "а.bmp", "а.ico", "а.avif"]) assert.equal(kinds(name), 0, name);
  for (const name of ["а.svg", "а.SVG"]) assert.equal(kinds(name), 1, name);
  for (const name of ["а.html", "а.HTM"]) assert.equal(kinds(name), 2, name);
  for (const name of ["а.md", "png", "а.png.txt", "а.xhtml", "а.pdf", "а.tif"]) assert.equal(kinds(name), -1, name);
});
