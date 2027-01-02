#requires -Version 5.1
[CmdletBinding()]
param (
    [string]$OutputDirectory,
    [string]$SeedCompiler,
    [switch]$RefreshRepositorySeed
)

$ErrorActionPreference = 'Stop'

if ([string]::IsNullOrWhiteSpace($OutputDirectory) -or $args.Count -ne 0) {
    throw 'Usage: bootstrap-self-hosted-windows.ps1 <new-output-directory> [seed-compiler] [-RefreshRepositorySeed]'
}

if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -and $env:PROCESSOR_ARCHITEW6432 -ne 'AMD64') {
    throw 'self-hosted bootstrap requires Windows x86-64'
}

function Test-PeX64 {
    param([Parameter(Mandatory = $true)][string]$Path)

    $stream = [System.IO.File]::OpenRead($Path)
    try {
        if ($stream.Length -lt 64) {
            return $false
        }
        $reader = [System.IO.BinaryReader]::new($stream)
        $stream.Position = 0
        if ($reader.ReadUInt16() -ne 0x5a4d) {
            return $false
        }
        $stream.Position = 0x3c
        $peOffset = $reader.ReadInt32()
        if ($peOffset -lt 64 -or $peOffset + 26 -gt $stream.Length) {
            return $false
        }
        $stream.Position = $peOffset
        $signature = $reader.ReadUInt32()
        $machine = $reader.ReadUInt16()
        $stream.Position = $peOffset + 24
        $optionalHeaderMagic = $reader.ReadUInt16()
        return $signature -eq 0x00004550 -and $machine -eq 0x8664 -and $optionalHeaderMagic -eq 0x020b
    } finally {
        $stream.Dispose()
    }
}

$repositoryRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
$refreshFromRustHost = $RefreshRepositorySeed -and [string]::IsNullOrWhiteSpace($SeedCompiler)
if ($refreshFromRustHost) {
    $SeedCompiler = Join-Path $OutputDirectory 'rust-host-stage-zero.exe'
} elseif ([string]::IsNullOrWhiteSpace($SeedCompiler)) {
    $SeedCompiler = Join-Path $repositoryRoot 'generated\anu-seed-windows-x86_64.exe'
} else {
    $SeedCompiler = [System.IO.Path]::GetFullPath($SeedCompiler)
}

if (Test-Path -LiteralPath $OutputDirectory) {
    throw "output directory already exists: $OutputDirectory"
}
if (-not $refreshFromRustHost) {
    if (-not (Test-Path -LiteralPath $SeedCompiler -PathType Leaf)) {
        throw "Windows compiler seed is missing: $SeedCompiler"
    }
    if (-not (Test-PeX64 -Path $SeedCompiler)) {
        throw "compiler seed is not a Windows x86-64 PE executable: $SeedCompiler"
    }
}

$requiredFiles = @(
    'language\compiler.anu',
    'lib\fraction.anu',
    'tests\core\03-control.anu',
    'tests\self-hosting\rational.anu',
    'tests\self-hosting\read-file.anu',
    'tests\self-hosting\read-file-input',
    'tests\self-hosting\read-file-overflow.anu',
    'tests\self-hosting\read-file-unterm.anu',
    'tests\self-hosting\read-file-missing.anu',
    'tests\self-hosting\write-file.anu',
    'tests\self-hosting\write-file-overflow.anu',
    'tests\self-hosting\write-file-unterm.anu',
    'tests\self-hosting\avx2-fill.anu',
    'tests\self-hosting\avx2-array-copy.anu'
)
foreach ($relativePath in $requiredFiles) {
    $path = Join-Path $repositoryRoot $relativePath
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "required bootstrap input is missing: $path"
    }
}
[System.IO.Directory]::CreateDirectory($OutputDirectory) | Out-Null
$utf8 = [System.Text.UTF8Encoding]::new($false)
$sourceBuilder = [System.Text.StringBuilder]::new()
$compilerSource = [System.IO.File]::ReadAllLines((Join-Path $repositoryRoot 'language\compiler.anu'), $utf8)
foreach ($line in $compilerSource) {
    if ($line.StartsWith('mod ', [System.StringComparison]::Ordinal) -and $line.EndsWith(';')) {
        $moduleName = $line.Substring(4, $line.Length - 5)
        if ($moduleName -notmatch '^[a-z_]+$') {
            throw "unsupported compiler module declaration: $line"
        }
        $modulePath = Join-Path $repositoryRoot ("language\{0}.anu" -f $moduleName)
        if (-not (Test-Path -LiteralPath $modulePath -PathType Leaf)) {
            throw "compiler module is missing: $modulePath"
        }
        $moduleSource = [System.IO.File]::ReadAllText($modulePath, $utf8).TrimEnd()
        [void]$sourceBuilder.Append("mod $moduleName {`n$moduleSource`n}`n")
    } else {
        [void]$sourceBuilder.Append("$line`n")
    }
}
$fraction = [System.IO.File]::ReadAllText((Join-Path $repositoryRoot 'lib\fraction.anu'), $utf8).TrimEnd()
$sourceText = $sourceBuilder.ToString()
$linuxTargetDeclaration = 'const TARGET_PE: u32 = 0;'
if ([regex]::Matches($sourceText, [regex]::Escape($linuxTargetDeclaration)).Count -ne 1) {
    throw 'expected exactly one Linux TARGET_PE declaration in the expanded compiler source'
}
$sourceText = $sourceText.Replace($linuxTargetDeclaration, 'const TARGET_PE: u32 = 1;')
$sourceText += "`nmod __anu_default_fraction {`n$fraction`n}`nuse crate::__anu_default_fraction::Fraction;`n"
$compilerSourcePath = Join-Path $OutputDirectory 'compiler.anu'
[System.IO.File]::WriteAllText($compilerSourcePath, $sourceText, $utf8)

function Test-FilesEqual {
    param(
        [Parameter(Mandatory = $true)][string]$LeftPath,
        [Parameter(Mandatory = $true)][string]$RightPath
    )

    $left = [System.IO.File]::OpenRead($LeftPath)
    $right = [System.IO.File]::OpenRead($RightPath)
    try {
        if ($left.Length -ne $right.Length) {
            return $false
        }
        $leftBuffer = [byte[]]::new(8192)
        $rightBuffer = [byte[]]::new(8192)
        while ($left.Position -lt $left.Length) {
            $count = [int][System.Math]::Min($leftBuffer.Length, $left.Length - $left.Position)
            $leftCount = 0
            while ($leftCount -lt $count) {
                $read = $left.Read($leftBuffer, $leftCount, $count - $leftCount)
                if ($read -eq 0) {
                    return $false
                }
                $leftCount += $read
            }
            $rightCount = 0
            while ($rightCount -lt $count) {
                $read = $right.Read($rightBuffer, $rightCount, $count - $rightCount)
                if ($read -eq 0) {
                    return $false
                }
                $rightCount += $read
            }
            for ($index = 0; $index -lt $count; $index++) {
                if ($leftBuffer[$index] -ne $rightBuffer[$index]) {
                    return $false
                }
            }
        }
        return $right.Position -eq $right.Length
    } finally {
        $left.Dispose()
        $right.Dispose()
    }
}

function Invoke-RedirectedProcess {
    param(
        [Parameter(Mandatory = $true)][string]$Executable,
        [string[]]$Arguments = @(),
        [string]$InputPath,
        [string]$WorkingDirectory,
        [Parameter(Mandatory = $true)][string]$OutputPath
    )

    $startInfo = [System.Diagnostics.ProcessStartInfo]::new()
    $startInfo.FileName = $Executable
    $startInfo.Arguments = [string]::Join(' ', $Arguments)
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    if (-not [string]::IsNullOrEmpty($WorkingDirectory)) {
        $startInfo.WorkingDirectory = $WorkingDirectory
    }
    $startInfo.RedirectStandardInput = $true
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    $process = [System.Diagnostics.Process]::new()
    $process.StartInfo = $startInfo
    $started = $false
    $output = $null
    try {
        if (-not $process.Start()) {
            throw "failed to start process: $Executable"
        }
        $started = $true
        $stderrTask = $process.StandardError.ReadToEndAsync()
        $output = [System.IO.File]::Open(
            $OutputPath,
            [System.IO.FileMode]::CreateNew,
            [System.IO.FileAccess]::Write,
            [System.IO.FileShare]::None
        )
        if (-not [string]::IsNullOrEmpty($InputPath)) {
            $input = [System.IO.File]::OpenRead($InputPath)
            try {
                $input.CopyTo($process.StandardInput.BaseStream)
            } finally {
                $input.Dispose()
            }
        }
        $process.StandardInput.Close()
        $process.StandardOutput.BaseStream.CopyTo($output)
        $output.Dispose()
        $output = $null
        $process.WaitForExit()
        return [pscustomobject]@{
            ExitCode = $process.ExitCode
            StandardError = $stderrTask.GetAwaiter().GetResult()
        }
    } finally {
        if ($null -ne $output) {
            $output.Dispose()
        }
        if ($started -and -not $process.HasExited) {
            $process.Kill()
            $process.WaitForExit()
        }
        $process.Dispose()
    }
}

function Compile-Generation {
    param(
        [Parameter(Mandatory = $true)][string]$Compiler,
        [Parameter(Mandatory = $true)][string]$OutputPath,
        [Parameter(Mandatory = $true)][string]$Stage
    )

    $result = Invoke-RedirectedProcess `
        -Executable $Compiler `
        -Arguments @('--compile-stdin') `
        -InputPath $compilerSourcePath `
        -OutputPath $OutputPath
    if ($result.ExitCode -ne 0) {
        throw "compiler failed while producing $Stage (exit $($result.ExitCode)): $($result.StandardError)"
    }
    if (-not [string]::IsNullOrEmpty($result.StandardError)) {
        throw "compiler wrote to stderr while producing $($Stage): $($result.StandardError)"
    }
    if (-not (Test-PeX64 -Path $OutputPath)) {
        throw "$Stage is not a Windows x86-64 PE executable"
    }
}

function Run-SmokeProgram {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string]$SourcePath,
        [string]$InputText,
        [string]$ExpectedOutput,
        [string]$ExpectedError,
        [string]$WorkingDirectory,
        [switch]$ExpectFailure
    )

    $executablePath = Join-Path $OutputDirectory "$Name.exe"
    $compileResult = Invoke-RedirectedProcess `
        -Executable $generationSeven `
        -Arguments @('--compile-stdin') `
        -InputPath $SourcePath `
        -OutputPath $executablePath
    if ($compileResult.ExitCode -ne 0 -or -not [string]::IsNullOrEmpty($compileResult.StandardError)) {
        throw "generation seven failed to compile the $Name smoke program: $($compileResult.StandardError)"
    }
    if (-not (Test-PeX64 -Path $executablePath)) {
        throw "self-hosted $Name smoke program is not a Windows x86-64 PE executable"
    }

    $outputPath = Join-Path $OutputDirectory "$Name.stdout"
    $inputPath = $null
    if ($PSBoundParameters.ContainsKey('InputText')) {
        $inputPath = Join-Path $OutputDirectory "$Name.stdin"
        [System.IO.File]::WriteAllBytes($inputPath, $utf8.GetBytes($InputText))
    }
    $runResult = Invoke-RedirectedProcess -Executable $executablePath -InputPath $inputPath `
        -WorkingDirectory $WorkingDirectory -OutputPath $outputPath
    if ($ExpectFailure) {
        if ($runResult.ExitCode -eq 0 -or (Get-Item -LiteralPath $outputPath).Length -ne 0 -or
            [string]::IsNullOrEmpty($ExpectedError) -or -not $runResult.StandardError.Contains($ExpectedError)) {
            throw "self-hosted $Name smoke program should fail without writing stdout"
        }
        Write-Host "$($Name): expected failure verified"
        return
    }
    if ($runResult.ExitCode -ne 0 -or -not [string]::IsNullOrEmpty($runResult.StandardError)) {
        throw "self-hosted $Name smoke program failed to run (exit $($runResult.ExitCode)): $($runResult.StandardError)"
    }
    $actualOutput = [System.IO.File]::ReadAllBytes($outputPath)
    $expectedBytes = $utf8.GetBytes($ExpectedOutput)
    if ($actualOutput.Length -ne $expectedBytes.Length) {
        throw "self-hosted $Name smoke program returned unexpected output length $($actualOutput.Length); expected $($expectedBytes.Length)"
    }
    for ($index = 0; $index -lt $expectedBytes.Length; $index++) {
        if ($actualOutput[$index] -ne $expectedBytes[$index]) {
            throw "self-hosted $Name smoke program returned unexpected output"
        }
    }
    Write-Host "$($Name): output verified"
}

if ($refreshFromRustHost) {
    $rustHostCompiler = Join-Path $repositoryRoot 'target\debug\anu.exe'
    if (-not (Test-Path -LiteralPath $rustHostCompiler -PathType Leaf)) {
        throw "Rust-hosted CLI is missing; build it first: $rustHostCompiler"
    }
    $rustHostResult = Invoke-RedirectedProcess `
        -Executable $rustHostCompiler `
        -Arguments @('--compile-stdin') `
        -InputPath $compilerSourcePath `
        -OutputPath $SeedCompiler
    if ($rustHostResult.ExitCode -ne 0 -or -not [string]::IsNullOrEmpty($rustHostResult.StandardError)) {
        throw "Rust-hosted stage-zero compiler failed: $($rustHostResult.StandardError)"
    }
    if (-not (Test-PeX64 -Path $SeedCompiler)) {
        throw 'Rust-hosted stage-zero compiler did not produce a Windows x86-64 PE executable'
    }
    Write-Host 'Rust-hosted stage-zero PE candidate created.'
}

$generationOne = Join-Path $OutputDirectory 'generation-one.exe'
Compile-Generation -Compiler $SeedCompiler -OutputPath $generationOne -Stage 'generation one'
$generationPaths = @($generationOne)
for ($stage = 2; $stage -le 7; $stage++) {
    $previousGeneration = $generationPaths[$generationPaths.Count - 1]
    $generationName = @('', 'one', 'two', 'three', 'four', 'five', 'six', 'seven')[$stage]
    $generationPath = Join-Path $OutputDirectory "generation-$generationName.exe"
    Compile-Generation -Compiler $previousGeneration -OutputPath $generationPath -Stage "generation $generationName"
    $generationPaths += $generationPath
}

if ($RefreshRepositorySeed) {
    $stableGeneration = $generationPaths[1]
    for ($index = 1; $index -lt $generationPaths.Count; $index++) {
        if (-not (Test-FilesEqual -LeftPath $stableGeneration -RightPath $generationPaths[$index])) {
            throw "self-hosted compiler generations 2 and $($index + 1) differ"
        }
    }
} else {
    for ($index = 0; $index -lt $generationPaths.Count; $index++) {
        if (-not (Test-FilesEqual -LeftPath $SeedCompiler -RightPath $generationPaths[$index])) {
            throw "compiler seed and generation $($index + 1) differ"
        }
    }
}
$generationSeven = $generationPaths[6]

$rationalSourcePath = Join-Path $OutputDirectory 'default-rational.anu'
$rationalSource = [System.IO.File]::ReadAllText((Join-Path $repositoryRoot 'tests\self-hosting\rational.anu'), $utf8).TrimEnd()
[System.IO.File]::WriteAllText(
    $rationalSourcePath,
    "$rationalSource`nmod __anu_default_fraction {`n$fraction`n}`nuse crate::__anu_default_fraction::Fraction;`n",
    $utf8
)

Run-SmokeProgram -Name 'control' `
    -SourcePath (Join-Path $repositoryRoot 'tests\core\03-control.anu') `
    -ExpectedOutput "120 5`n"
Run-SmokeProgram -Name 'read-stdin-small' `
    -SourcePath (Join-Path $repositoryRoot 'tests\semantics\8-read-stdin.anu') `
    -InputText 'abc' `
    -ExpectedOutput "3 97`n"
Run-SmokeProgram -Name 'read-some-small' `
    -SourcePath (Join-Path $repositoryRoot 'tests\semantics\8-read-some.anu') `
    -InputText 'abcde' `
    -ExpectedOutput "3 97`n"
Run-SmokeProgram -Name 'read-file' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\read-file.anu') `
    -ExpectedOutput "file read ok`n"
Run-SmokeProgram -Name 'write-file' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\write-file.anu') `
    -ExpectedOutput "file write ok`n" `
    -WorkingDirectory $OutputDirectory
Run-SmokeProgram -Name 'write-buffer-overflow' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\write-buffer-overflow.anu') `
    -ExpectedError 'out of' `
    -ExpectFailure
Run-SmokeProgram -Name 'read-file-unterm' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\read-file-unterm.anu') `
    -ExpectedError 'assertion failed' `
    -ExpectFailure
Run-SmokeProgram -Name 'read-file-missing' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\read-file-missing.anu') `
    -ExpectedError 'assertion failed' `
    -ExpectFailure
Run-SmokeProgram -Name 'read-file-overflow' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\read-file-overflow.anu') `
    -ExpectedError 'assertion failed' `
    -ExpectFailure
Run-SmokeProgram -Name 'write-file-overflow' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\write-file-overflow.anu') `
    -ExpectedError 'out of' `
    -ExpectFailure
Run-SmokeProgram -Name 'write-file-unterm' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\write-file-unterm.anu') `
    -ExpectedError 'assertion failed' `
    -ExpectFailure
Run-SmokeProgram -Name 'write-buffer-small' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\write-buffer-small.anu') `
    -ExpectedOutput "Anu`n"
Run-SmokeProgram -Name 'rational' -SourcePath $rationalSourcePath `
    -ExpectedOutput "3/10 1/2`n18446744073709551616`n"
Run-SmokeProgram -Name 'avx2-fill' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\avx2-fill.anu') `
    -ExpectedOutput "12345 12345 12345 12345 12345`n"
Run-SmokeProgram -Name 'avx2-array-copy' `
    -SourcePath (Join-Path $repositoryRoot 'tests\self-hosting\avx2-array-copy.anu') `
    -ExpectedOutput "209865`n"

if ($RefreshRepositorySeed) {
    $repositorySeedPath = Join-Path $repositoryRoot 'generated\anu-seed-windows-x86_64.exe'
    if (-not (Test-Path -LiteralPath $repositorySeedPath -PathType Leaf)) {
        throw "Windows compiler seed is missing: $repositorySeedPath"
    }
    $temporarySeedPath = "$repositorySeedPath.tmp.$PID"
    if (Test-Path -LiteralPath $temporarySeedPath) {
        throw "temporary Windows compiler seed already exists: $temporarySeedPath"
    }
    $backupSeedPath = "$repositorySeedPath.backup.$PID"
    if (Test-Path -LiteralPath $backupSeedPath) {
        throw "backup Windows compiler seed already exists: $backupSeedPath"
    }
    try {
        [System.IO.File]::Copy($generationPaths[1], $temporarySeedPath)
        [System.IO.File]::Replace($temporarySeedPath, $repositorySeedPath, $backupSeedPath)
        if (-not (Test-FilesEqual -LeftPath $repositorySeedPath -RightPath $generationSeven)) {
            throw "refreshed Windows compiler seed differs from generation seven; original seed remains at $backupSeedPath"
        }
        Remove-Item -LiteralPath $backupSeedPath -Force
    } finally {
        if (Test-Path -LiteralPath $temporarySeedPath) {
            Remove-Item -LiteralPath $temporarySeedPath -Force
        }
    }
    Write-Host 'Updated the checked-in Windows compiler seed from the verified generation two.'
    $seedHashPath = $repositorySeedPath
} else {
    $seedHashPath = $SeedCompiler
}

$seedHash = (Get-FileHash -LiteralPath $seedHashPath -Algorithm SHA256).Hash.ToLowerInvariant()
Write-Host "Verified self-hosted Windows compiler generations: $OutputDirectory"
Write-Host "generation-seven SHA-256: $seedHash"
