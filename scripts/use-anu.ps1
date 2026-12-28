$ErrorActionPreference = 'Stop'

$repositoryRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$targetRoot = Join-Path $repositoryRoot 'target'
$binaryName = 'anu.exe'
$candidatePaths = [System.Collections.Generic.List[string]]::new()

if ($env:ANU_BIN) {
    $candidatePaths.Add($env:ANU_BIN)
}

$candidatePaths.Add((Join-Path $targetRoot "release\$binaryName"))
$candidatePaths.Add((Join-Path $targetRoot "debug\$binaryName"))

$packageParents = [System.Collections.Generic.List[string]]::new()
$packageParents.Add($repositoryRoot)
$packageParents.Add((Join-Path $repositoryRoot 'dist'))
$packageParents.Add((Join-Path $targetRoot 'agent-tools\anu'))

if (Test-Path -LiteralPath $targetRoot -PathType Container) {
    Get-ChildItem -LiteralPath $targetRoot -Directory -Filter 'release-v*' | ForEach-Object {
        $packageParents.Add($_.FullName)
    }
}

foreach ($parent in $packageParents) {
    if (Test-Path -LiteralPath $parent -PathType Container) {
        Get-ChildItem -LiteralPath $parent -Directory -Filter 'anu-v*-windows-x86_64' |
            ForEach-Object { $candidatePaths.Add((Join-Path $_.FullName $binaryName)) }
    }
}

$binaryPath = $null
foreach ($candidate in $candidatePaths) {
    if (Test-Path -LiteralPath $candidate -PathType Leaf) {
        $binaryPath = [System.IO.Path]::GetFullPath($candidate)
        break
    }
}

if (-not $binaryPath) {
    $archives = [System.Collections.Generic.List[System.IO.FileInfo]]::new()
    $archiveParents = [System.Collections.Generic.List[string]]::new()
    $archiveParents.Add((Join-Path $repositoryRoot 'dist'))

    if (Test-Path -LiteralPath $targetRoot -PathType Container) {
        Get-ChildItem -LiteralPath $targetRoot -Directory -Filter 'release-v*' | ForEach-Object {
            $archiveParents.Add($_.FullName)
        }
    }

    foreach ($parent in $archiveParents) {
        if (Test-Path -LiteralPath $parent -PathType Container) {
            Get-ChildItem -LiteralPath $parent -File -Filter 'anu-v*-windows-x86_64.zip' |
                ForEach-Object { $archives.Add($_) }
        }
    }

    $archive = $archives | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($archive) {
        $checksumFile = Join-Path $archive.DirectoryName 'SHA256SUMS'
        if (Test-Path -LiteralPath $checksumFile -PathType Leaf) {
            $expectedHash = $null
            foreach ($line in [System.IO.File]::ReadAllLines($checksumFile)) {
                $parts = $line -split '\s+', 2
                if ($parts.Count -eq 2 -and [System.IO.Path]::GetFileName($parts[1].TrimStart('*')) -eq $archive.Name) {
                    $expectedHash = $parts[0]
                    break
                }
            }

            if (-not $expectedHash -or $expectedHash -notmatch '^[0-9a-fA-F]{64}$') {
                throw "No valid SHA-256 entry for $($archive.Name) in $checksumFile"
            }

            $actualHash = (Get-FileHash -LiteralPath $archive.FullName -Algorithm SHA256).Hash
            if ($actualHash -ne $expectedHash) {
                throw "SHA-256 mismatch for $($archive.Name)"
            }
        }

        $extractRoot = Join-Path $targetRoot 'agent-tools\anu'
        $extractDirectory = Join-Path $extractRoot $archive.BaseName
        if (Test-Path -LiteralPath $extractDirectory) {
            throw "Anu package directory already exists but contains no usable ${binaryName}: $extractDirectory"
        }

        New-Item -ItemType Directory -Path $extractRoot -Force | Out-Null
        Expand-Archive -LiteralPath $archive.FullName -DestinationPath $extractDirectory
        $binaryPath = Join-Path $extractDirectory $binaryName
        if (-not (Test-Path -LiteralPath $binaryPath -PathType Leaf)) {
            throw "The Windows package did not contain ${binaryName}: $($archive.FullName)"
        }

        $binaryPath = [System.IO.Path]::GetFullPath($binaryPath)
    }
}

if (-not $binaryPath) {
    $installedCommand = Get-Command $binaryName -CommandType Application -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($installedCommand) {
        $binaryPath = [System.IO.Path]::GetFullPath($installedCommand.Source)
    }
}

if (-not $binaryPath) {
    throw "Anu binary not found. Run 'cargo build --release --locked' from the repository root, then source this script again."
}

$binaryDirectory = [System.IO.Path]::GetDirectoryName($binaryPath)
$pathEntries = @($env:PATH -split [regex]::Escape([System.IO.Path]::PathSeparator))
$alreadyOnPath = $false
foreach ($entry in $pathEntries) {
    if ($entry -and [string]::Equals($entry.TrimEnd('\'), $binaryDirectory.TrimEnd('\'), [System.StringComparison]::OrdinalIgnoreCase)) {
        $alreadyOnPath = $true
        break
    }
}

if (-not $alreadyOnPath) {
    $env:PATH = "$binaryDirectory$([System.IO.Path]::PathSeparator)$env:PATH"
}

$env:ANU_BIN = $binaryPath
Write-Output "Anu added to this PowerShell process: $binaryPath"
