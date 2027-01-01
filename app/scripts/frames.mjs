// What a window of this program shows from its first moment on: a second program looks at it
// again and again, as Windows draws it. Only this one window is asked for its picture, never
// the screen, so nothing of another program is read. It looks from the desktop of the window.
import { spawn } from "node:child_process";
import { QUIET } from "./window.mjs";

const LOOK = `
using System; using System.Diagnostics; using System.Drawing; using System.Drawing.Imaging; using System.Runtime.InteropServices; using System.Text;
public static class F {
  delegate bool Each(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr p);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, int[] r);
  [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, int[] r);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint how);
  static IntPtr Find(uint pid) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h, p) => { uint of; GetWindowThreadProcessId(h, out of); if (of != pid || !IsWindowVisible(h)) return true;
      var s = new StringBuilder(99); GetClassName(h, s, 99); if (s.ToString() != "Tauri Window") return true; found = h; return false; }, IntPtr.Zero);
    return found;
  }
  // Of the page: the part of it that is light, in percent. Of the bar with the title: how light it is, 0 to 255.
  // The time runs from the first moment that the window is there; on a busy computer it comes late.
  public static void Watch(uint pid, int ms) {
    var time = Stopwatch.StartNew(); long until = 60000; bool seen = false;
    while (time.ElapsedMilliseconds < until) {
      IntPtr h = Find(pid); if (h == IntPtr.Zero) { System.Threading.Thread.Sleep(2); continue; }
      var all = new int[4]; var page = new int[4];
      // It may be gone, or have no size yet.
      if (!GetWindowRect(h, all) || !GetClientRect(h, page) || page[3] < 50) continue;
      int width = all[2] - all[0], height = all[3] - all[1]; if (width < 50 || height < 50) continue;
      long at = time.ElapsedMilliseconds; if (!seen) { seen = true; until = at + ms; }
      using (var picture = new Bitmap(width, height, PixelFormat.Format32bppRgb)) {
        using (var g = Graphics.FromImage(picture)) { IntPtr dc = g.GetHdc(); PrintWindow(h, dc, 2); g.ReleaseHdc(dc); }
        int top = height - page[3] - 8, light = 0, count = 0;
        for (int x = 1; x < 16; x++) for (int y = 1; y < 12; y++) { var c = picture.GetPixel(width * x / 16, top + (height - top) * y / 12); count++; if (c.GetBrightness() > 0.5) light++; }
        Console.WriteLine(at + " " + light * 100 / count + " " + (int)(picture.GetPixel(width / 2, top / 2).GetBrightness() * 255));
      }
    }
  }
}`;

/** Ready to look; with the number of a process it does, for so many milliseconds from the first picture. */
export async function frames(ms = 5000) {
  const text = `$ProgressPreference='SilentlyContinue'\nAdd-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'\n${LOOK}\n'@\n[Console]::WriteLine('ready')\n[F]::Watch([uint32][Console]::In.ReadLine(), ${ms})`;
  const eyes = spawn(QUIET, ["powershell.exe", "-NoProfile", "-NonInteractive", "-EncodedCommand", Buffer.from(text, "utf16le").toString("base64")], { stdio: ["pipe", "pipe", "pipe"] });
  let said = "";
  let wrong = "";
  eyes.stderr.on("data", (d) => (wrong += d));
  const ended = new Promise((r) => eyes.on("close", r));
  await new Promise((yes, no) => {
    eyes.stdout.on("data", (d) => ((said += d), said.includes("ready") && yes()));
    void ended.then(() => no(new Error("nothing looks at the window")));
  });
  return async (pid) => {
    eyes.stdin.end(`${pid}\n`);
    await ended;
    if (wrong) console.log(`     looking at the window: ${wrong.slice(0, 400)}`);
    return said.split(/\r?\n/).filter((l) => /^\d+ /.test(l)).map((l) => l.split(" ").map(Number)).map(([at, light, title]) => ({ at, light, title }));
  };
}
