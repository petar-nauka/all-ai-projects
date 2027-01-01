// The programs that a trial has started, asked of Windows. A program is known by its number and the time
// at which it was made: Windows gives a number again.
import { execFileSync } from "node:child_process";
import { until } from "./wait.mjs";

/** All that run now. */
function running() {
  const ask =
    "Get-CimInstance Win32_Process | Where-Object CreationDate | Select-Object ProcessId,ParentProcessId,Name,PrivatePageCount,WorkingSetSize,KernelModeTime,UserModeTime,@{n='Made';e={$_.CreationDate.Ticks}} | ConvertTo-Json -Compress";
  const mb = (n) => Math.round(n / 1024 / 1024);
  return JSON.parse(execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ask], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 })).map((p) => ({
    id: p.ProcessId,
    parent: p.ParentProcessId,
    made: p.Made,
    name: p.Name,
    /** Memory in MB, and the time of the processor in seconds. */
    own: mb(p.PrivatePageCount),
    set: mb(p.WorkingSetSize),
    busy: (p.KernelModeTime + p.UserModeTime) / 1e7,
  }));
}

/** Of these programs, and of all that they started, those that run. One is given by its number, or as an
 * earlier answer gave it: then what it started is found also after its own end. */
export function family(...first) {
  const all = running();
  const known = first.map((one) => (typeof one === "number" ? all.find((p) => p.id === one) : one)).filter(Boolean);
  const found = [];
  const add = (p) => found.some((f) => f.id === p.id) || found.push(p);
  for (const one of known) {
    const now = all.find((p) => p.id === one.id);
    if (now?.made === one.made) add(now);
    // What was made after its number went to another program is of that one.
    const before = now && now.made !== one.made ? now.made : Infinity;
    all.filter((p) => p.parent === one.id && p.made >= one.made && p.made < before).forEach(add);
  }
  for (const one of found) all.filter((p) => p.parent === one.id && p.made >= one.made).forEach(add);
  return found;
}

/** Those of these programs that still run after they were given time to end. WebView2 goes by itself 1
 * to 2 seconds after its window, on a busy computer after more than a minute. */
export async function left(programs, patience = 120_000) {
  let still = programs;
  const none = () => {
    const all = running();
    still = still.filter((p) => all.some((q) => q.id === p.id && q.made === p.made));
    return !still.length;
  };
  if (programs.length) await until("the programs to end", none, Boolean, { patience }).catch(() => {});
  return still;
}

export const named = (programs) => programs.map((p) => `${p.name} ${p.id}`);
