// Looks into the built programs for paths of the computer they were built on. The compiler
// writes them unless trim-paths is set in src-tauri/Cargo.toml. Ends with 1 if it finds any.
import { existsSync, readFileSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { basename, resolve } from "node:path";

const folder = resolve(import.meta.dirname, "../src-tauri/target/release");
const programs = process.argv.slice(2);
if (!programs.length) programs.push(...["project-desk", "desk-claude-event", "desk-claude-limits", "desk-secret", "desk-helper", "desk-mcp", "desk-opencode-search", "desk-board", "desk-test-client"].map((name) => `${folder}/${name}.exe`));

const user = userInfo().username;
const wanted = [homedir(), resolve(import.meta.dirname, "../.."), `\\${user}\\`, `/${user}/`].flatMap((p) => [
  p,
  p.replaceAll("\\", "/"),
  p.replaceAll("\\", "\\\\"),
]);
const ways = ["utf8", "utf16le"];

let bad = false;
for (const program of programs) {
  if (!existsSync(program)) {
    console.error(`${basename(program)}: not built`);
    bad = true;
    continue;
  }
  const bytes = readFileSync(program);
  let count = 0;
  for (const way of ways) {
    // Text in UTF-16 can begin at an odd place too.
    for (const from of way === "utf8" ? [0] : [0, 1]) {
      const text = bytes.subarray(from).toString(way).toLowerCase();
      for (const w of new Set(wanted)) count += text.split(w.toLowerCase()).length - 1;
    }
  }
  console.log(`${basename(program)}: ${count} paths of this computer`);
  bad ||= count > 0;
}
process.exit(bad ? 1 : 0);
