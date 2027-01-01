# The keyboard of Windows for real.mjs. Reads one order a line, answers with one line.
#   idle            seconds since somebody last touched the keyboard or the mouse
#   front <pid>     whether the window in front is of this process, and the layout of its keyboard
#   keys <pid> <vk>...   presses these together, only while that window is in front
Add-Type -Namespace Desk -Name Keys -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct Last { public uint size; public uint time; }
[DllImport("user32.dll")] public static extern bool GetLastInputInfo(ref Last last);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
[DllImport("user32.dll")] public static extern uint MapVirtualKey(uint key, uint how);
[DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr more);
public static double Idle() { Last l = new Last(); l.size = 8; GetLastInputInfo(ref l); return unchecked((uint)Environment.TickCount - l.time) / 1000.0; }
public static uint Front(out uint thread) { uint p; thread = GetWindowThreadProcessId(GetForegroundWindow(), out p); return p; }
'@
while ($null -ne ($line = [Console]::In.ReadLine())) {
  $order = $line.Trim() -split ' '
  $thread = [uint32]0
  switch ($order[0]) {
    'idle' { [Console]::Out.WriteLine([Desk.Keys]::Idle().ToString('0', [cultureinfo]::InvariantCulture)) }
    'front' {
      $process = [Desk.Keys]::Front([ref]$thread)
      [Console]::Out.WriteLine(('{0} {1:X4}' -f ($process -eq [uint32]$order[1]), ([Desk.Keys]::GetKeyboardLayout($thread).ToInt64() -band 0xffff)))
    }
    'keys' {
      if ([Desk.Keys]::Front([ref]$thread) -ne [uint32]$order[1]) { [Console]::Out.WriteLine('another window'); break }
      $all = @($order[2..($order.Count - 1)] | ForEach-Object { [byte]$_ })
      # Looked at again before each key, the last one above all: Alt+F4 would close the window that
      # came in front meanwhile. What is down already is let go in every case.
      $down = @()
      $said = 'pressed'
      foreach ($k in $all) {
        $scan = [byte][Desk.Keys]::MapVirtualKey($k, 0)
        if ([Desk.Keys]::Front([ref]$thread) -ne [uint32]$order[1]) { $said = 'another window'; break }
        [Desk.Keys]::keybd_event($k, $scan, 0, [UIntPtr]::Zero)
        $down = @($k) + $down
        Start-Sleep -Milliseconds 25
      }
      foreach ($k in $down) { [Desk.Keys]::keybd_event($k, [byte][Desk.Keys]::MapVirtualKey($k, 0), 2, [UIntPtr]::Zero); Start-Sleep -Milliseconds 15 }
      [Console]::Out.WriteLine($said)
    }
  }
}
