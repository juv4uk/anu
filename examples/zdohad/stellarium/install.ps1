# Puts Zdohad into Stellarium: builds the parts, lays them in one folder, gives Stellarium the keys and makes a shortcut on the desktop.
#   install.ps1 -Anu PATH\anu.exe [-Folder C:\Users\...\Zdohad] [-Stellarium FOLDER] [-Settings FOLDER]
# Needed: rustc, Git for Windows, Stellarium with the plugin "Remote Control" switched on. Nothing of the settings of Stellarium is changed.
param([Parameter(Mandatory)][string]$Anu, [string]$Folder = "$HOME\Zdohad", [string]$Stellarium = 'C:\Program Files\Stellarium', [string]$Settings = "$env:APPDATA\Stellarium", [string]$Rustc = 'rustc', [string]$Kit = "$HOME\Downloads\rattle-for-windows\rattle-for-windows")
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot; $parts = Split-Path $here
foreach ($f in $Folder, "$Folder\sky", "$Folder\photos", "$Settings\scripts") { New-Item -ItemType Directory -Force $f | Out-Null }
# drift and wander work all the time, so they are built with the optimizing Ratl when it is at hand, see fast.sh; the answers are the same.
$sh = 'C:\Program Files\Git\bin\sh.exe'
foreach ($p in 'gaze', 'expect', 'names', 'place', 'cloud', 'wander', 'say', 'shells', 'almanac', 'watch', 'drift') {
    if ($p -in 'drift', 'wander' -and (Test-Path "$Kit\build.ps1") -and (Test-Path $sh)) {
        $env:ANU = $Anu -replace '\\', '/'; $env:RATL_KIT = $Kit -replace '\\', '/'
        Push-Location $Folder
        & $sh ("$parts\fast.sh" -replace '\\', '/') ("$parts\$p.anu" -replace '\\', '/') $p | Out-Null
        $good = $LASTEXITCODE -eq 0
        Remove-Item *.rt, *.pdb -ErrorAction Ignore
        Pop-Location
        if ($good) { continue }
    }
    & $Anu build "$parts\$p.anu" "$Folder\$p.exe" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "$p was not built" }
}
& $Rustc --edition 2021 -O "$here\bridge.rs" -o "$Folder\bridge.exe"
if ($LASTEXITCODE -ne 0) { throw 'the bridge was not built' }
Remove-Item "$Folder\bridge.pdb" -ErrorAction Ignore
Copy-Item "$parts\one.sh", "$parts\clouds.sh", "$parts\say-uk.lines", "$here\photo.ps1" $Folder
Copy-Item "$here\answers-uk.lines" "$Folder\answers.lines"
Copy-Item "$Stellarium\stars\hip_gaia3\stars_0_0v0_*.cat", "$Stellarium\stars\hip_gaia3\stars_1_0v0_*.cat" "$Folder\sky"
Copy-Item "$here\zdohad-*.ssc" "$Settings\scripts"
$s = (New-Object -ComObject WScript.Shell).CreateShortcut("$([Environment]::GetFolderPath('Desktop'))\Здогад у Stellarium.lnk")
$s.TargetPath = "$Folder\bridge.exe"; $s.Arguments = "`"$Folder`" `"$Stellarium\stellarium.exe`""; $s.WorkingDirectory = $Folder; $s.IconLocation = "$Stellarium\stellarium.exe,0"
$s.Save()
'ok'
