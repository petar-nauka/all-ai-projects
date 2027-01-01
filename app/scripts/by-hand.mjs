// The built window for a person to try, on data of its own and with stand-ins in place of
// Claude Code and Codex: nobody logs in and nothing is sent. Used by the scripts by-hand-*.mjs.
import { execFileSync, spawn } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

export const built = resolve(import.meta.dirname, "../src-tauri/target/release");

/** A folder in the temporary folder. The names are fixed in the scripts, so that nothing else
 * can be removed. With `remove` on the command line it is removed and the script ends. */
export function placeFor(name) {
  const place = join(tmpdir(), name);
  if (process.argv[2] === "remove") {
    try {
      rmSync(place, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
    } catch {
      // Said below: what counts is what is left.
    }
    console.log(existsSync(place) ? `Не всичко е изтрито. Затвори пробния прозорец и опитай пак: ${place}` : "Пробната папка е изтрита.");
    process.exit(existsSync(place) ? 1 : 0);
  }
  return place;
}

/** Makes somebody who does not exist the one who is logged in with each account: a name that
 * src-tauri/crates/test-client/src/account.rs knows. With `once` only at the
 * first start, and where the script has not written who: a logout by hand stays a logout. */
export function logIn(place, who, once = false) {
  const mark = join(place, "data/logged-in.txt");
  if (once && existsSync(mark)) return;
  for (const account of ["claude-personal", "claude-work", "codex-personal", "codex-work"]) {
    const home = join(place, "data/profiles", account);
    const [variable, file] = account.startsWith("codex") ? ["CODEX_HOME", "account.json"] : ["CLAUDE_CONFIG_DIR", "login.json"];
    if (once && existsSync(join(home, file))) continue;
    mkdirSync(home, { recursive: true });
    const env = { ...process.env, [variable]: home };
    delete env[variable === "CODEX_HOME" ? "CLAUDE_CONFIG_DIR" : "CODEX_HOME"];
    execFileSync(join(built, "desk-test-client.exe"), ["--log-in", who], { env, stdio: "ignore" });
  }
  writeFileSync(mark, "");
}

/** Puts the stand-ins there and opens the window on the data in `place`. `more` holds variables
 * for it. */
export function openWindow(place, more = {}) {
  const programs = join(place, "programs");
  mkdirSync(programs, { recursive: true });
  try {
    for (const name of ["claude", "codex"]) copyFileSync(join(built, "desk-test-client.exe"), join(programs, `${name}.exe`));
    copyFileSync(join(built, "desk-codex-stand-in.exe"), join(programs, "desk-codex-stand-in.exe"));
  } catch (e) {
    // They are in use while a trial window is open.
    if (e.code !== "EBUSY" && e.code !== "EPERM") throw e;
  }
  logIn(place, "ana", true);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  // No other program of this computer can be found from here.
  const env = { ...process.env, ...more, PROJECT_DESK_DATA_DIR: join(place, "data"), [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` };
  spawn(join(built, "project-desk.exe"), [], { env, detached: true, stdio: "ignore" }).unref();
}
