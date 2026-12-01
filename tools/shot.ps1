# Saves a picture of a process's main window (PrintWindow, the window's own content even when
# covered), for the bench: powershell -File tools/shot.ps1 <process name> <png path>
param([string]$Name, [string]$Path)
$cs = @'
using System; using System.Runtime.InteropServices; using System.Drawing;
public static class NonbigRShot {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  public static bool Shot(IntPtr h, string path) {
    RECT r; if (!GetWindowRect(h, out r) || r.R - r.L < 64) return false;
    using (var bmp = new Bitmap(r.R - r.L, r.B - r.T)) {
      using (var g = Graphics.FromImage(bmp)) { var dc = g.GetHdc(); PrintWindow(h, dc, 2); g.ReleaseHdc(dc); }
      bmp.Save(path, System.Drawing.Imaging.ImageFormat.Png);
    }
    return true;
  }
}
'@
if (-not ("NonbigRShot" -as [type])) { Add-Type -TypeDefinition $cs -ReferencedAssemblies System.Drawing }
$p = Get-Process -Name $Name -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if ($p) { [void][NonbigRShot]::Shot($p.MainWindowHandle, $Path) }
