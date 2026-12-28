param(
    [Parameter(Mandatory = $true)]
    [string]$CsvPath
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $CsvPath -PathType Leaf)) {
    throw "Benchmark CSV not found: $CsvPath"
}

$records = @(Import-Csv -LiteralPath $CsvPath)
$bootstrapRecords = @($records | Where-Object { $_.record_type -eq 'bootstrap' })
$workloadRecords = @($records | Where-Object { $_.record_type -eq 'workload' })
$generationNumbers = @(
    $bootstrapRecords |
        ForEach-Object { [int]$_.generation } |
        Sort-Object -Unique
)

if ($generationNumbers.Count -eq 0 -or $workloadRecords.Count -eq 0) {
    throw 'Benchmark CSV must contain bootstrap and workload records.'
}

foreach ($generation in $generationNumbers) {
    $generationBootstrap = @(
        $bootstrapRecords | Where-Object { [int]$_.generation -eq $generation }
    )
    $generationWorkloads = @(
        $workloadRecords |
            Where-Object { [int]$_.generation -eq $generation } |
            Sort-Object workload
    )

    if ($generationBootstrap.Count -ne 1 -or $generationWorkloads.Count -eq 0) {
        throw "Benchmark CSV has incomplete records for generation $generation."
    }

    $bootstrap = $generationBootstrap[0]
    $compileResults = ($generationWorkloads | ForEach-Object {
        "$($_.workload)=$($_.compile_median_ms) ms"
    }) -join '; '
    $runtimeResults = ($generationWorkloads | Where-Object {
        -not [string]::IsNullOrWhiteSpace($_.run_median_ms)
    } | ForEach-Object {
        "$($_.workload)=$($_.run_median_ms) ms"
    }) -join '; '
    if ([string]::IsNullOrWhiteSpace($runtimeResults)) {
        $runtimeResults = 'not measured'
    }

    $identity = if ([string]::IsNullOrWhiteSpace($bootstrap.byte_identical_to_previous)) {
        'baseline'
    } else {
        $bootstrap.byte_identical_to_previous
    }
    $message = "CPU $($bootstrap.host_cpu); bootstrap $($bootstrap.compile_median_ms) ms; compiler $($bootstrap.compiler_bytes) bytes; identical to previous: $identity; compile medians: $compileResults; runtime medians: $runtimeResults; samples $($bootstrap.samples), warmups $($bootstrap.warmups)"
    $message = $message.Replace('%', '%25').Replace("`r", '%0D').Replace("`n", '%0A')
    Write-Output "::notice title=Self-hosted generation $generation benchmark::$message"
}
