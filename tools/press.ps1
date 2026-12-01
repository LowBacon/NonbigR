# Presses a key in a process's main window for the bench (tools/bench.sh):
#   powershell -File tools/press.ps1 <process name> <key: Enter, Esc, Space, W, A, S, D, ...> [HoldMs] [-Post]
# By default the window is brought to the front and the key goes through the system's input
# (keybd_event), as a real key: the title reads keys only while its window has focus. -Post
# posts the window messages instead, without focus.
param([string]$Name, [string]$Key, [int]$HoldMs = 120, [switch]$Post)
$cs = @'
using System; using System.Runtime.InteropServices;
public static class NonbigRPress {
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint code, uint type);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  public static void PostDown(IntPtr h, uint vk) {
    uint sc = MapVirtualKey(vk, 0);
    PostMessage(h, 0x0100, (IntPtr)vk, (IntPtr)(1 | (sc << 16)));
  }
  public static void PostUp(IntPtr h, uint vk) {
    uint sc = MapVirtualKey(vk, 0);
    PostMessage(h, 0x0101, (IntPtr)vk, (IntPtr)(1 | (sc << 16) | (1u << 30) | (1u << 31)));
  }
  // An Alt tap lets this process hand the foreground to another window.
  public static bool Front(IntPtr h) {
    if (GetForegroundWindow() == h) return true;
    keybd_event(0x12, 0, 0, UIntPtr.Zero);
    keybd_event(0x12, 0, 2, UIntPtr.Zero);
    ShowWindow(h, 9);
    SetForegroundWindow(h);
    return GetForegroundWindow() == h;
  }
  public static void Key(uint vk, bool up) {
    byte sc = (byte)MapVirtualKey(vk, 0);
    keybd_event((byte)vk, sc, up ? 2u : 0u, UIntPtr.Zero);
  }
}
'@
if (-not ("NonbigRPress" -as [type])) { Add-Type -TypeDefinition $cs }
$codes = @{ Enter = 0x0D; Esc = 0x1B; Space = 0x20; Up = 0x26; Down = 0x28; Left = 0x25; Right = 0x27 }
$vk = if ($codes.ContainsKey($Key)) { $codes[$Key] } else { [int][char]$Key.ToUpper() }
$p = Get-Process -Name $Name -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $p) { exit 1 }
$h = $p.MainWindowHandle
if ($Post) {
  [NonbigRPress]::PostDown($h, [uint32]$vk); Start-Sleep -Milliseconds $HoldMs; [NonbigRPress]::PostUp($h, [uint32]$vk)
  exit 0
}
if (-not [NonbigRPress]::Front($h)) { Write-Output "the window did not come to the front"; exit 2 }
Start-Sleep -Milliseconds 150
[NonbigRPress]::Key([uint32]$vk, $false); Start-Sleep -Milliseconds $HoldMs; [NonbigRPress]::Key([uint32]$vk, $true)
