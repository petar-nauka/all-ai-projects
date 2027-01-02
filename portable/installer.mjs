// Makes the installer for another computer from a build that is already accepted:
//
//   node project-desk/portable/installer.mjs <folder of the build> <SHA-256 of project-desk.exe> [folder to make] [--licences <folder>]
//
// The licences are those of make.mjs. An installer is made to be given, so without them it stops.
//
// It builds no program. Tauri packs the given files in a folder of its own under TEMP, and the
// installer comes into `out/installer/<number>`, with the script it was made from. The number is
// the one in the program, also when the code is at a later one already. The first time Tauri
// downloads NSIS and its plugin into %LOCALAPPDATA%\tauri. With `--tools` in the end it only does that
// and stops before anything of it runs.
//
// What is changed in the script of Tauri is in CHANGES, the words are in installer-bg.nsh and -en.nsh, the
// settings in ../app/src-tauri/tauri.installer.conf.json. The installer is never run here.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { PAGES, licencesIn, numberIn, pageFor } from "./page.mjs";

const here = import.meta.dirname;
const app = resolve(here, "../app");
const PROGRAM = "project-desk.exe";
const HELPER = "desk-claude-event.exe";
/** In the folder they stand alone in their own, and the settings of Tauri put them there again. */
const TOOLS = ["desk-secret.exe", "desk-helper.exe", "desk-mcp.exe", "desk-claude-limits.exe", "desk-opencode-search.exe", "desk-board.exe"];
const given = process.argv.slice(2);
const at = given.indexOf("--licences");
const [, whose = resolve(here, "..")] = at < 0 ? [] : given.splice(at, 2);
const [build, wanted, last] = given;
const only = last === "--tools";

/** The script of Tauri CLI 2.13.1. Another one has to be read by a person before it is changed here. */
const KNOWN_SCRIPT = "444178db4fafc82124a198a1cb087d98b8695ee34d15f4215b3620f684ab7068";
const CHANGES = [
  {
    why: "%LOCALAPPDATA%\\Project Desk holds the data and the logins, so the program goes elsewhere",
    old: '      StrCpy $INSTDIR "$LOCALAPPDATA\\${PRODUCTNAME}"\n',
    new: '      StrCpy $INSTDIR "$LOCALAPPDATA\\Programs\\${PRODUCTNAME}"\n',
  },
  {
    why: "and not there either when a folder is given with /D=",
    old: '\n\n  !if "${INSTALLMODE}" == "both"\n    !insertmacro MULTIUSER_INIT\n  !endif\n',
    new: `
  ; The folder of the data and what is in it. It keeps the first name of the program
  StrLen $R9 "$LOCALAPPDATA\\Project Desk\\"
  StrCpy $R8 "$INSTDIR\\" $R9
  \${If} $R8 == "$LOCALAPPDATA\\Project Desk\\"
    MessageBox MB_ICONSTOP "$(notAmongTheData)" /SD IDOK
    Abort
  \${EndIf}

  !if "\${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_INIT
  !endif
`,
  },
  {
    why: "the first page says where it goes; there is no page to choose another folder",
    old: "!insertmacro MUI_PAGE_WELCOME\n",
    new: '!define MUI_WELCOMEPAGE_TEXT "$(welcomeText)"\n!insertmacro MUI_PAGE_WELCOME\n',
  },
  {
    why: "as above",
    old: "; 5. Choose install directory page\n!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive\n!insertmacro MUI_PAGE_DIRECTORY\n",
    new: "; 5. No page for another folder\n",
  },
  {
    why: "one shortcut, that of the Start menu, which the program itself keeps too; none on the desktop",
    old: "; Use show readme button in the finish page as a button create a desktop shortcut\n!define MUI_FINISHPAGE_SHOWREADME\n!define MUI_FINISHPAGE_SHOWREADME_TEXT \"$(createDesktop)\"\n!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateOrUpdateDesktopShortcut\n",
    new: "",
  },
  {
    why: "as above",
    old: "  ; Create desktop shortcut for silent and passive installers\n  ; because finish page will be skipped\n  ${If} $PassiveMode = 1\n  ${OrIf} ${Silent}\n    Call CreateOrUpdateDesktopShortcut\n  ${EndIf}\n\n",
    new: "",
  },
  {
    why: "the tick for deleting the data would delete another folder; the page says what stays instead",
    old: '!include "pages\\uninstall-confirm.nsh"\n!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow\n!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.ConfirmLeave\n',
    new: '!define MUI_UNCONFIRMPAGE_TEXT_TOP "$(confirmRemoval)"\n',
  },
  {
    why: "as above, from the command line",
    old: "\n  ; Delete app data without user interaction (e.g. in silent or passive mode),\n  ; also pre-checks the `Delete app data` check box in interactive mode\n  ${GetOptions} $InstallerArgs \"/DELETEAPPDATA\" $DeleteAppDataCheckboxState\n  ${IfNot} ${Errors}\n    StrCpy $DeleteAppDataCheckboxState 1\n  ${EndIf}\n",
    new: "",
  },
  {
    why: "the removal takes what the installer wrote for itself, leaves the data and says where they are",
    old: '  ; Delete app data if the checkbox is selected\n  ; and if not updating\n  ${If} $DeleteAppDataCheckboxState = 1\n  ${AndIf} $UpdateMode <> 1\n    ; Clear the install location $INSTDIR from registry\n    DeleteRegKey SHCTX "${MANUPRODUCTKEY}"\n    DeleteRegKey /ifempty SHCTX "${MANUKEY}"\n\n    ; Clear the install language from registry\n    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "Installer Language"\n    DeleteRegKey /ifempty HKCU "${MANUPRODUCTKEY}"\n    DeleteRegKey /ifempty HKCU "${MANUKEY}"\n\n    SetShellVarContext current\n    RmDir /r "$APPDATA\\${BUNDLEID}"\n    RmDir /r "$LOCALAPPDATA\\${BUNDLEID}"\n  ${EndIf}\n',
    new: `  ; The place and the language that the installer has kept for itself
  \${If} $UpdateMode <> 1
    DeleteRegKey SHCTX "\${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "\${MANUKEY}"
  \${EndIf}

  ; The data stay, and the user is told where
  \${If} $PassiveMode <> 1
  \${AndIf} $UpdateMode <> 1
    \${If} \${FileExists} "$INSTDIR\\\${MAINBINARYNAME}.exe"
      MessageBox MB_ICONEXCLAMATION "$(notAllRemoved)" /SD IDOK
    \${ElseIf} \${FileExists} "$LOCALAPPDATA\\Project Desk\\*.*"
      MessageBox MB_ICONINFORMATION "$(dataStays)" /SD IDOK
    \${EndIf}
  \${EndIf}
`,
  },
];

function stop(why) {
  console.error(`Инсталаторът не е направен. ${why}`);
  process.exit(1);
}
const sum = (bytes, how = "sha256") => createHash(how).update(bytes).digest("hex");
const sumOf = (file) => sum(readFileSync(file));

/** The script inside the installed Tauri CLI, with \n at the ends of its lines. */
function scriptOfTauri() {
  const cli = join(app, "node_modules/@tauri-apps/cli-win32-x64-msvc/cli.win32-x64-msvc.node");
  const all = readFileSync(cli);
  const begin = all.indexOf("Target {{installer_target}}");
  const last = "Function un.SkipIfPassive\r\n  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}\r\nFunctionEnd\r\n";
  const end = all.indexOf(last, begin);
  if (begin < 0 || end < 0) stop("В тази версия на Tauri скриптът на инсталатора не се намира.");
  const text = all.subarray(begin, end + last.length);
  if (sum(text) !== KNOWN_SCRIPT) stop(`Скриптът на инсталатора в Tauri е друг (${sum(text)}). Трябва да се прочете, преди да се променя.`);
  return text.toString("utf8").replaceAll("\r\n", "\n");
}

function changed(script) {
  for (const { why, old, new: put } of CHANGES) {
    if (script.split(old).length !== 2) stop(`В скрипта на Tauri не се намира точно веднъж мястото за: ${why}`);
    // With a function, because $ means something in a text.
    script = script.replace(old, () => put);
  }
  return script;
}

if (!build || !/^[0-9a-f]{64}$/.test(wanted ?? "") || (!only && last?.startsWith("-"))) stop("Трябват папката на приетата програма и нейният SHA-256.");
if (sumOf(join(resolve(build), PROGRAM)) !== wanted) stop(`${PROGRAM} в тази папка не е с този SHA-256.`);

const licences = licencesIn(whose);
if (!licences && !only) stop("Няма LICENSE и THIRD-PARTY-LICENSES.txt, а инсталаторът се прави, за да се даде. Папката им се казва с --licences.");
const place = mkdtempSync(join(tmpdir(), "desk-installer-"));
process.on("exit", () => rmSync(place, { recursive: true, force: true }));
// What may be carried to another computer is decided and checked there.
const carried = join(place, "carried");
const made = spawnSync(process.execPath, [join(here, "make.mjs"), resolve(build), carried], { encoding: "utf8" });
if (made.status !== 0) stop(made.stderr);

const src = join(place, "src-tauri");
const release = join(src, "target/release");
mkdirSync(join(src, "src"), { recursive: true });
mkdirSync(join(src, "icons"));
mkdirSync(release, { recursive: true });
let version;
try {
  version = numberIn(readFileSync(join(carried, PROGRAM)));
  // By the names of the sources: tauri.installer.conf.json gives them those that the user sees.
  for (const source of Object.values(PAGES)) writeFileSync(join(src, source), pageFor(join(carried, PROGRAM), "инсталирана", source));
  for (const [file, name] of licences ?? []) copyFileSync(file, join(src, name));
} catch (e) {
  stop(e.message);
}
// Tauri asks this file only for the name and the version. Nothing is compiled from it.
writeFileSync(join(src, "Cargo.toml"), `[package]\nname = "project-desk"\nversion = "${version}"\nedition = "2024"\n\n[workspace]\n`);
writeFileSync(join(src, "src/main.rs"), 'fn main() {\n    compile_error!("only for the installer");\n}\n');
for (const name of ["tauri.conf.json", "tauri.installer.conf.json", "icons/icon.ico"]) copyFileSync(join(app, "src-tauri", name), join(src, name));
copyFileSync(join(carried, HELPER), join(src, HELPER));
for (const name of TOOLS) copyFileSync(join(carried, "tools", name), join(src, name));
copyFileSync(join(carried, PROGRAM), join(release, PROGRAM));
const script = changed(scriptOfTauri());
// Without these two files Tauri stops after the download and before NSIS runs.
if (!only) {
  for (const name of ["installer-bg.nsh", "installer-en.nsh"]) writeFileSync(join(src, name), readFileSync(join(here, name), "utf8").replaceAll("\r\n", "\n"));
  writeFileSync(join(src, "installer.nsi"), script);
}

const env = Object.fromEntries(Object.entries(process.env).filter(([name]) => !/^(TAURI_|CARGO_TARGET|CARGO_BUILD)/i.test(name)));
const args = ["bundle", "--bundles", "nsis", "--config", join(src, "tauri.installer.conf.json"), "--no-sign", "--no-binary-patching", "--ci", "--verbose"];
const ran = spawnSync(process.execPath, [join(app, "node_modules/@tauri-apps/cli/tauri.js"), ...args], {
  cwd: place,
  env: { ...env, CARGO_NET_OFFLINE: "true" },
  encoding: "utf8",
});
const said = `${ran.stdout}${ran.stderr}`;
if (only) {
  console.log(said);
  process.exit(0);
}
if (ran.status !== 0) stop(said);
if (sumOf(join(release, PROGRAM)) !== wanted) stop("Tauri е променил програмата, докато я е опаковал.");

const filled = join(release, "nsis/x64/installer.nsi");
const bundle = join(release, "bundle/nsis");
const [setup, ...others] = existsSync(bundle) ? readdirSync(bundle).filter((name) => name.endsWith(".exe")) : [];
if (!setup || others.length || !existsSync(filled)) stop(`Tauri не остави един инсталатор и неговия скрипт.\n${said}`);
const out = last ? resolve(last) : join(here, "out/installer", version);
mkdirSync(out, { recursive: true });
const strange = readdirSync(out).filter((name) => ![setup, "installer.nsi", "hashes.txt"].includes(name));
if (strange.length) stop(`В ${out} има и нещо друго: ${strange.join(", ")}. Премести го и пусни скрипта пак.`);
copyFileSync(join(bundle, setup), join(out, setup));
copyFileSync(filled, join(out, "installer.nsi"));
const sums = [
  [sumOf(join(out, setup)), setup],
  [wanted, `${PROGRAM}, inside`],
  [sumOf(join(carried, HELPER)), `${HELPER}, inside`],
  ...TOOLS.map((name) => [sumOf(join(carried, "tools", name)), `tools\\${name}, inside`]),
];
writeFileSync(join(out, "hashes.txt"), sums.map((line) => `${line.join("  ")}\n`).join(""));
// What it warned of, and whether it downloaded anything this time.
console.log(said.split(/\r?\n/).filter((line) => /warn|downloading/i.test(line)).join("\n"));
console.log(`Инсталаторът е готов: ${join(out, setup)}`);
console.log(sums.map((line) => line.join("  ")).join("\n"));
