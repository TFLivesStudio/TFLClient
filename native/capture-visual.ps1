# Captures rendered Windows client area, not a synthetic mockup.
# A hosted runner may lack a composited interactive desktop; preserve evidence
# and report inconclusive captures instead of claiming visual equality.
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Capture {
    [StructLayout(LayoutKind.Sequential)] public struct Rect {public int Left, Top, Right, Bottom;}
    [StructLayout(LayoutKind.Sequential)] public struct Pt {public int X,Y;}
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd,out Rect rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd,ref Pt point);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd,IntPtr hdc,uint flags);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
'@
[Capture]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Path 'visual-evidence' -Force | Out-Null
foreach ($variant in @('pixel-dark','modern-light','pixel-oled')) {
  foreach ($page in @('home','library','detail','studio','settings')) {
    $name="$page-$variant"
    $env:TFL_GPUI_VISUAL_FIXTURE=$name
    $process=Start-Process -FilePath './TFLClient-GPUI-Preview/tflclient-gpui.exe' -PassThru
    try {
      $deadline=(Get-Date).AddSeconds(20)
      do {
        Start-Sleep -Milliseconds 300
        $process.Refresh()
        if ($process.HasExited) {throw "fixture exited $($process.ExitCode)"}
      } while ($process.MainWindowHandle -eq 0 -and (Get-Date) -lt $deadline)
      if (!$process.MainWindowHandle) {throw "No native window: $name"}
      $hwnd=$process.MainWindowHandle
      [Capture]::SetForegroundWindow($hwnd) | Out-Null
      Start-Sleep -Milliseconds 1200
      $r=New-Object Capture+Rect
      [Capture]::GetClientRect($hwnd,[ref]$r) | Out-Null
      $pt=New-Object Capture+Pt
      [Capture]::ClientToScreen($hwnd,[ref]$pt) | Out-Null
      $bmp=[System.Drawing.Bitmap]::new($r.Right,$r.Bottom)
      $g=[System.Drawing.Graphics]::FromImage($bmp)
      try {
        $g.CopyFromScreen($pt.X,$pt.Y,0,0,$bmp.Size)
        $bmp.Save((Join-Path (Resolve-Path visual-evidence) "$name.png"),[System.Drawing.Imaging.ImageFormat]::Png)
      } finally {$g.Dispose();$bmp.Dispose()}
      Write-Host "Captured $name $($r.Right)x$($r.Bottom)"
    } catch {
      Write-Warning "$name : $_"
    } finally {
      if (!$process.HasExited) { Stop-Process -Id $process.Id -Force }
    }
  }
}
Remove-Item Env:TFL_GPUI_VISUAL_FIXTURE -ErrorAction SilentlyContinue
