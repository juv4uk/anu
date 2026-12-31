# The bridge to OpenCode: gives it a fresh kit and a task, then runs every program it claims
# something about. The message goes through opencode-lyst.ps1 of the ecosystem repository
# (https://opencode.ai/docs/server/); only open material may go, the model is a third party's.
#
#   pwsh -File scripts/opencode.ps1 -Name docs-check -Task "Try every system:: function."
#   pwsh -File scripts/opencode.ps1 -Name docs-check -Check      only run its programs again
param(
    [Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Name,
    [string]$Task,
    [switch]$Check,
    [int]$Wait = 500,
    [string]$Folder = "$HOME\Documents\opencode-anu",
    [string]$Letter = "$HOME\Documents\GitHub\ecosystem\scripts\opencode-lyst.ps1"
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$work = Join-Path $Folder "tasks\$Name"
$anu = Join-Path $Folder 'anu.exe'

if (-not $Check) {
    if (-not $Task) { throw 'Give -Task, or -Check.' }
    cargo build --release --locked --manifest-path (Join-Path $root 'Cargo.toml') --quiet
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
    New-Item -ItemType Directory -Force $work | Out-Null
    Copy-Item (Join-Path $root 'target\release\anu.exe') $anu -Force
    Copy-Item (Join-Path $root 'docs\reference\language.md') $Folder -Force
    Copy-Item (Join-Path $root 'scripts\opencode-rules.md') (Join-Path $Folder 'AGENTS.md') -Force
    foreach ($part in 'lib', 'examples') { Copy-Item (Join-Path $root $part) $Folder -Recurse -Force }
    $text = "Your rules are in AGENTS.md of this folder; read them first. Task folder: tasks/$Name/. Task: $Task"
    & pwsh -NoProfile -File $Letter -Teka $Folder -Chekaty $Wait $text
}

# What OpenCode says it saw, against what the computer sees now.
$right = 0; $wrong = @()
foreach ($program in Get-ChildItem $work -Filter *.anu -ErrorAction SilentlyContinue) {
    $base = Join-Path $work $program.BaseName
    if (-not (Test-Path "$base.out")) { $wrong += "$($program.Name): no .out"; continue }
    $start = [Diagnostics.ProcessStartInfo]::new($anu)
    $start.ArgumentList.Add('run'); $start.ArgumentList.Add($program.FullName)
    $start.RedirectStandardInput = $true; $start.RedirectStandardOutput = $true; $start.RedirectStandardError = $true
    $start.WorkingDirectory = $work
    $run = [Diagnostics.Process]::Start($start)
    $out = $run.StandardOutput.ReadToEndAsync(); $err = $run.StandardError.ReadToEndAsync()
    if (Test-Path "$base.in") { $run.StandardInput.Write((Get-Content "$base.in" -Raw)) }
    $run.StandardInput.Close()
    if (-not $run.WaitForExit(60000)) { $run.Kill($true); $wrong += "$($program.Name): ran over a minute"; continue }
    $now = ($out.Result + $err.Result).Replace("`r", '').Trim()
    $claimed = ([string](Get-Content "$base.out" -Raw)).Replace("`r", '').Trim()
    if ($now -ceq $claimed) { $right++ } else { $wrong += "$($program.Name): prints [$now], claimed [$claimed]" }
}
"Repeats: $right. Does not repeat: $($wrong.Count)."
$wrong
if (Test-Path (Join-Path $work 'report.md')) { 'Report: ' + (Join-Path $work 'report.md') }
