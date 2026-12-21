# Captures rendered Windows client area, not a synthetic mockup.
# A hosted runner may lack a composited interactive desktop; preserve evidence
# and report inconclusive captures instead of claiming visual equality.
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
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
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd,IntPtr after,int x,int y,int cx,int cy,uint flags);
    [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)] public struct DevMode {
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string DeviceName;
        public short SpecVersion,DriverVersion,Size,DriverExtra;
        public int Fields,PositionX,PositionY,DisplayOrientation,DisplayFixedOutput;
        public short Color,Duplex,YResolution,TTOption,Collate;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string FormName;
        public short LogPixels;
        public int BitsPerPel,PelsWidth,PelsHeight,DisplayFlags,DisplayFrequency,ICMMethod,ICMIntent,MediaType,DitherType,Reserved1,Reserved2,PanningWidth,PanningHeight;
    }
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern bool EnumDisplaySettings(string device,int mode,ref DevMode dm);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int ChangeDisplaySettings(ref DevMode dm,int flags);
    public static int TryResolution(int width,int height) {
        var dm=new DevMode(); dm.Size=(short)Marshal.SizeOf(typeof(DevMode));
        if (!EnumDisplaySettings(null,-1,ref dm)) return -99;
        dm.PelsWidth=width;dm.PelsHeight=height;dm.Fields=0x180000;
        return ChangeDisplaySettings(ref dm,0);
    }
}
'@
[Capture]::SetProcessDPIAware() | Out-Null
$res=[Capture]::TryResolution(1600,1000)
Write-Host "Desktop resize status $res"
Start-Sleep -Milliseconds 500
$work=[System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
Write-Host "Desktop working area $work"
New-Item -ItemType Directory -Path 'visual-evidence' -Force | Out-Null
foreach ($variant in @('pixel-dark','modern-light','pixel-oled')) {
  $pages = if ($variant -eq 'pixel-dark') {
    @('home','library','detail','servers','studio','settings','settings-general','settings-game','settings-scenes','home-animated','wizard-grid','wizard-list','instance-settings','options-general','options-accounts','options-addons','options-console','options-integrations','options-updates')
  } else {
    @('home','library','detail','studio','settings','home-animated')
  }
  foreach ($page in $pages) {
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
      $w=[Math]::Min(1280,$work.Width)
      $h=[Math]::Min(820,$work.Height)
      [Capture]::SetWindowPos($hwnd,[IntPtr]::Zero,$work.X,$work.Y,$w,$h,0x40) | Out-Null
      [Capture]::SetForegroundWindow($hwnd) | Out-Null
      Start-Sleep -Milliseconds 1200
      $r=New-Object Capture+Rect
      [Capture]::GetClientRect($hwnd,[ref]$r) | Out-Null
      $pt=New-Object Capture+Pt
      [Capture]::ClientToScreen($hwnd,[ref]$pt) | Out-Null
      if ($pt.X -lt $work.X -or $pt.Y -lt $work.Y -or ($pt.X+$r.Right) -gt $work.Right -or ($pt.Y+$r.Bottom) -gt $work.Bottom) {
          Write-Warning "Unreliable screenshot: $name window outside working area; not claiming parity."
          continue
      }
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
