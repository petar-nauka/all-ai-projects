// The mouse with its button held, moved in steps through the debugging port. For the trial of this
// part, for that of the projects panel and for the pictures. `w` is what they drive the window with.
import { execFileSync } from "node:child_process";

const later = (ms) => new Promise((r) => setTimeout(r, ms));

/** The mouse of the computer no longer reaches this window: standing over it, it would say in the
 * middle of a drag that no button is held. What comes through the debugging port still does. Only
 * for a window that is seen: on the desktop that is not shown there is no mouse and nobody else. */
export async function closeToMouse(w) {
  if (!process.env.DESK_QUIET_SHOW) return;
  // Nor does it hear that a window of somebody else has come in front, which ends a drag too.
  await w.js(`addEventListener("blur",e=>e.isTrusted&&e.stopImmediatePropagation(),true)`);
  await w.js(`window.mouseGone=new Promise(r=>addEventListener("pointerout",r,{capture:true,once:true}));0`);
  const text = `Add-Type -AssemblyName System.Drawing, System.Windows.Forms
    Add-Type -Namespace Trial -Name Window -ReferencedAssemblies System.Drawing -MemberDefinition '
      [DllImport("user32.dll")] public static extern bool EnableWindow(System.IntPtr window, bool on);
      [DllImport("user32.dll")] public static extern bool IsWindowEnabled(System.IntPtr window);
      [DllImport("user32.dll")] public static extern System.IntPtr WindowFromPoint(System.Drawing.Point point);
      [DllImport("user32.dll")] public static extern System.IntPtr GetAncestor(System.IntPtr window, uint which);'
    $window = (Get-Process -Id ${w.pid}).MainWindowHandle
    $under = [Trial.Window]::GetAncestor([Trial.Window]::WindowFromPoint([System.Windows.Forms.Cursor]::Position), 2)
    [void][Trial.Window]::EnableWindow($window, $false)
    "$window $([Trial.Window]::IsWindowEnabled($window)) $($under -eq $window)"`;
  const seen = execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", text], { encoding: "utf8" }).trim();
  if (!/^[1-9]\d* False (True|False)$/.test(seen)) throw new Error(`the window still hears the mouse: ${seen}`);
  // If the mouse stood there, the page hears later that it has left, on a busy computer after
  // seconds, and that would end a drag.
  if (seen.endsWith("True")) await w.js(`Promise.race([mouseGone,new Promise(r=>setTimeout(r,30000))]).then(()=>0)`);
  await later(500);
}

export function hand(w) {
  let at = [0, 0];
  const say = (type, more = {}) => w.send("Input.dispatchMouseEvent", { type, x: at[0], y: at[1], button: "left", buttons: 1, clickCount: 1, ...more });
  /** The middle of what this names, or so many points beside it. */
  const spot = (selector, dx = 0, dy = 0) =>
    w.js(`(()=>{const b=document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();return [b.x+b.width/2+${dx},b.y+b.height/2+${dy}]})()`);
  const me = {
    spot,
    async down(selector, dx, dy) {
      at = await spot(selector, dx, dy);
      await say("mouseMoved", { button: "none", buttons: 0 });
      await say("mousePressed");
    },
    /** To this point, in steps, as a hand goes. */
    async to([x, y], steps = 8) {
      const [fromX, fromY] = at;
      for (let i = 1; i <= steps; i++) {
        at = [fromX + ((x - fromX) * i) / steps, fromY + ((y - fromY) * i) / steps];
        await say("mouseMoved");
      }
      await later(40);
    },
    by: (dx, dy, steps) => me.to([at[0] + dx, at[1] + dy], steps),
    async up(times = 1) {
      await say("mouseReleased", { buttons: 0, clickCount: times });
      await later(80);
    },
    /** The whole of it: takes this one and lets it go there. */
    async drag(selector, there) {
      await me.down(selector);
      await me.to(there);
      await me.up();
    },
  };
  return me;
}
