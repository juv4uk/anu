# Makes a photograph ready for gaze.anu: 1152 x 768 points of grey, cut to 3 : 2 from the middle.
#   photo.ps1 PHOTOGRAPH FOLDER     writes photo.sky, and photo.png in colour, into FOLDER
# Says "ok FOCUS [TIME]": FOCUS in tenths of a point from the lens written in the photograph and a sensor 22.2 mm wide (Canon EOS 350D), or
# 36345 when nothing is written; TIME in UTC, from the clock of the camera, which is taken to go by the time of this computer.
param([string]$Photo, [string]$Folder)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
public static class Grey {
    public static byte[] Of(byte[] b) {
        var o = new byte[b.Length / 4];
        for (int i = 0; i < o.Length; i++) o[i] = (byte)((b[4 * i] * 29 + b[4 * i + 1] * 150 + b[4 * i + 2] * 77) / 256);
        return o;
    }
}
'@
$i = [Drawing.Image]::FromFile($Photo)
$focus = 36345; $time = ''
foreach ($p in $i.PropertyItems) {
    if ($p.Id -eq 37386 -and [BitConverter]::ToUInt32($p.Value, 4) -gt 0) {
        $mm = [BitConverter]::ToUInt32($p.Value, 0) / [BitConverter]::ToUInt32($p.Value, 4)
        if ($mm -gt 0) { $focus = [int]($mm / 22.2 * 11520) }
    }
    if ($p.Id -eq 36867) {
        $t = [Text.Encoding]::ASCII.GetString($p.Value).Trim([char]0, ' ')
        $d = [datetime]::MinValue
        if ([datetime]::TryParseExact($t, 'yyyy:MM:dd HH:mm:ss', [Globalization.CultureInfo]::InvariantCulture, 'AssumeLocal,AdjustToUniversal', [ref]$d)) { $time = $d.ToString('yyyy-MM-ddTHH:mm') }
    }
}
$w = $i.Width; $h = $i.Height
if ($w * 2 -gt $h * 3) { $w = [int]($h * 3 / 2) } else { $h = [int]($w * 2 / 3) }
$b = New-Object Drawing.Bitmap 1152, 768, ([Drawing.Imaging.PixelFormat]::Format32bppRgb)
$g = [Drawing.Graphics]::FromImage($b)
$g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'
$g.DrawImage($i, (New-Object Drawing.Rectangle 0, 0, 1152, 768), [int](($i.Width - $w) / 2), [int](($i.Height - $h) / 2), $w, $h, [Drawing.GraphicsUnit]::Pixel)
$g.Dispose(); $i.Dispose()
$l = $b.LockBits((New-Object Drawing.Rectangle 0, 0, 1152, 768), 'ReadOnly', 'Format32bppRgb')
$raw = New-Object byte[] (1152 * 768 * 4)
[Runtime.InteropServices.Marshal]::Copy($l.Scan0, $raw, 0, $raw.Length)
$b.UnlockBits($l)
[IO.File]::WriteAllBytes((Join-Path $Folder 'photo.sky'), [Grey]::Of($raw))
$b.Save((Join-Path $Folder 'photo.png'), [Drawing.Imaging.ImageFormat]::Png)
"ok $focus $time"
