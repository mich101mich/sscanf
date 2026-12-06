[CmdletBinding()]
param(
    [switch]$Quick,
    [switch]$SkipRuntime,
    [switch]$SkipCompile,
    [switch]$SkipNightly,
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'

$root = $PSScriptRoot
$resultsDir = Join-Path $root 'results'
New-Item -ItemType Directory -Path $resultsDir -Force | Out-Null

$versions = @(
    @{ Id = 'v0_4_4'; Label = '0.4.4'; Pkg = 'sscanf_bench_v044'; HasParser = $false },
    @{ Id = 'v0_5_0'; Label = '0.5.0'; Pkg = 'sscanf_bench_v050'; HasParser = $true },
    @{ Id = 'v1_0_0'; Label = '1.0.0 (dev)'; Pkg = 'sscanf_bench_v100'; HasParser = $true }
)

$cases = @('simple_str', 'simple_num', 'complex_no_num', 'complex_num')

# Sample counts
$coldSingleRuns = if ($Quick) { 20 } else { 50 }
$coldMultiRuns  = if ($Quick) { 10 } else { 25 }
$warmSamples    = if ($Quick) { 15 } else { 30 }
$multiIters     = 1000
$compileRuns    = if ($Quick) { 3 } else { 5 }

function Get-Stats {
    param([double[]]$Values)
    $sorted = $Values | Sort-Object
    $n = $sorted.Count
    if ($n -eq 0) {
        return [PSCustomObject]@{ Min = 0; Median = 0; Mean = 0; P95 = 0; Max = 0 }
    }
    $mid = [int][math]::Floor($n / 2)
    $median = if ($n % 2 -eq 1) { $sorted[$mid] } else { ($sorted[$mid - 1] + $sorted[$mid]) / 2.0 }
    $p95Idx = [math]::Min($n - 1, [int][math]::Floor(0.95 * $n))
    $mean = ($sorted | Measure-Object -Average).Average
    [PSCustomObject]@{
        Min    = $sorted[0]
        Median = $median
        Mean   = $mean
        P95    = $sorted[$p95Idx]
        Max    = $sorted[$n - 1]
    }
}

function Format-DurationNs {
    param([double]$Ns)
    if ($Ns -ge 1e6) {
        return ('{0:N3} ms' -f ($Ns / 1e6))
    } elseif ($Ns -ge 1e3) {
        return ('{0:N2} us' -f ($Ns / 1e3))
    } else {
        return ('{0:N1} ns' -f $Ns)
    }
}

function Format-Relative {
    param([double]$Base, [double]$Target)
    if ($Base -le 0 -or $Target -le 0) { return '-' }
    $ratio = $Base / $Target
    $pct = (($Target - $Base) / $Base) * 100.0
    if ($ratio -ge 1.0) {
        return ('{0:N2}x faster ({1:+0.0;-0.0;0.0}%)' -f $ratio, $pct)
    } else {
        return ('{0:N2}x slower ({1:+0.0;-0.0;0.0}%)' -f (1.0 / $ratio), $pct)
    }
}

function Invoke-ColdSamples {
    param(
        [string]$Exe,
        [string]$Case,
        [string]$Mode,
        [int]$Iters,
        [int]$Runs
    )
    # 2 warmup runs
    for ($i = 0; $i -lt 2; $i++) {
        & $Exe $Case $Mode $Iters | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "Warmup failed: $Exe $Case $Mode" }
    }
    $samples = New-Object System.Collections.Generic.List[double]
    for ($i = 0; $i -lt $Runs; $i++) {
        $out = & $Exe $Case $Mode $Iters
        if ($LASTEXITCODE -ne 0) { throw "Run failed: $Exe $Case $Mode" }
        $samples.Add([double]::Parse($out.Trim(), [System.Globalization.CultureInfo]::InvariantCulture))
    }
    return Get-Stats -Values $samples.ToArray()
}

function Invoke-WarmSamples {
    param(
        [string]$Exe,
        [string]$Case,
        [string]$Mode,
        [int]$Iters,
        [int]$Samples
    )
    $out = & $Exe $Case $Mode $Iters $Samples
    if ($LASTEXITCODE -ne 0) { throw "Warm run failed: $Exe $Case $Mode" }
    $vals = @()
    foreach ($line in $out) {
        $trimmed = "$line".Trim()
        if ($trimmed -ne '') {
            $vals += [double]::Parse($trimmed, [System.Globalization.CultureInfo]::InvariantCulture)
        }
    }
    return Get-Stats -Values $vals
}

# 1. Build runtime binaries
if (-not $SkipBuild) {
    Write-Host '=== Building runtime benchmark binaries (release) ===' -ForegroundColor Cyan
    foreach ($v in $versions) {
        $manifest = Join-Path $root "crates\$($v.Id)\Cargo.toml"
        Write-Host "Building $($v.Label)..."
        & cargo build --release --manifest-path $manifest --bin bench_runtime
        if ($LASTEXITCODE -ne 0) { throw "Failed to build $($v.Label)" }
    }
}

$runtimeRows = New-Object System.Collections.Generic.List[object]

if (-not $SkipRuntime) {
    Write-Host "`n=== Running runtime benchmarks ===" -ForegroundColor Cyan
    foreach ($case in $cases) {
        Write-Host "Case: $case" -ForegroundColor Yellow
        foreach ($v in $versions) {
            $exe = Join-Path $root "crates\$($v.Id)\target\release\bench_runtime.exe"

            # Cold single (sscanf!)
            $cs = Invoke-ColdSamples -Exe $exe -Case $case -Mode 'cold_single' -Iters 1 -Runs $coldSingleRuns
            # Cold multi (sscanf! x 1000)
            $cm = Invoke-ColdSamples -Exe $exe -Case $case -Mode 'cold_multi' -Iters $multiIters -Runs $coldMultiRuns
            # Warm batch (sscanf! x 1000) and per-parse
            $wm = Invoke-WarmSamples -Exe $exe -Case $case -Mode 'warm' -Iters $multiIters -Samples $warmSamples

            $runtimeRows.Add([PSCustomObject]@{
                Case               = $case
                Version            = $v.Label
                Api                = 'sscanf!'
                ColdSingleNs       = $cs.Median
                ColdMultiNs        = $cm.Median
                WarmSingleNs       = $wm.Median / $multiIters
                WarmMultiNs        = $wm.Median
                ColdSingleP95Ns    = $cs.P95
            })

            if ($v.HasParser) {
                $csp = Invoke-ColdSamples -Exe $exe -Case $case -Mode 'cold_single_parser' -Iters 1 -Runs $coldSingleRuns
                $cmp = Invoke-ColdSamples -Exe $exe -Case $case -Mode 'cold_multi_parser' -Iters $multiIters -Runs $coldMultiRuns
                $wmp = Invoke-WarmSamples -Exe $exe -Case $case -Mode 'warm_parser' -Iters $multiIters -Samples $warmSamples

                $runtimeRows.Add([PSCustomObject]@{
                    Case               = $case
                    Version            = $v.Label
                    Api                = 'sscanf_parser!'
                    ColdSingleNs       = $csp.Median
                    ColdMultiNs        = $cmp.Median
                    WarmSingleNs       = $wmp.Median / $multiIters
                    WarmMultiNs        = $wmp.Median
                    ColdSingleP95Ns    = $csp.P95
                })
            }
        }
    }
}

$compileRows = New-Object System.Collections.Generic.List[object]

if (-not $SkipCompile) {
    Write-Host "`n=== Running compile-time & proc-macro benchmarks ===" -ForegroundColor Cyan
    $hasNightly = $false
    if (-not $SkipNightly) {
        $toolchains = & rustup toolchain list 2>$null
        if ($toolchains -match 'nightly') {
            $hasNightly = $true
        }
    }

    $compileTargets = @('compile_baseline', 'compile_simple', 'compile_complex')

    foreach ($v in $versions) {
        $manifest = Join-Path $root "crates\$($v.Id)\Cargo.toml"
        $pkg = $v.Pkg
        Write-Host "Warming dependencies for $($v.Label)..."
        & cargo check --manifest-path $manifest --bins 2>&1 | Out-Null
        & cargo build --release --manifest-path $manifest --bins 2>&1 | Out-Null
        if ($hasNightly) {
            & cargo +nightly check --manifest-path $manifest --bins 2>&1 | Out-Null
        }

        foreach ($target in $compileTargets) {
            Write-Host "  Measuring $($v.Label) / $target..."

            # Stable cargo check
            $checkTimes = @()
            for ($r = 0; $r -lt $compileRuns; $r++) {
                & cargo clean --manifest-path $manifest -p $pkg 2>&1 | Out-Null
                $sw = [System.Diagnostics.Stopwatch]::StartNew()
                & cargo check --manifest-path $manifest --bin $target 2>&1 | Out-Null
                $sw.Stop()
                if ($LASTEXITCODE -ne 0) { throw "cargo check failed for $pkg $target" }
                $checkTimes += $sw.Elapsed.TotalMilliseconds
            }
            $checkStats = Get-Stats -Values $checkTimes

            # Stable cargo build --release
            $releaseTimes = @()
            for ($r = 0; $r -lt $compileRuns; $r++) {
                & cargo clean --release --manifest-path $manifest -p $pkg 2>&1 | Out-Null
                $sw = [System.Diagnostics.Stopwatch]::StartNew()
                & cargo build --release --manifest-path $manifest --bin $target 2>&1 | Out-Null
                $sw.Stop()
                if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed for $pkg $target" }
                $releaseTimes += $sw.Elapsed.TotalMilliseconds
            }
            $releaseStats = Get-Stats -Values $releaseTimes

            # Nightly -Z time-passes
            $expandMs = $null
            $typecheckMs = $null
            $rustcTotalMs = $null
            if ($hasNightly) {
                $expTimes = @()
                $tcTimes = @()
                $totTimes = @()
                for ($r = 0; $r -lt $compileRuns; $r++) {
                    & cargo +nightly clean --manifest-path $manifest -p $pkg 2>&1 | Out-Null
                    $out = & cargo +nightly rustc --manifest-path $manifest --bin $target -- -Z time-passes 2>&1
                    if ($LASTEXITCODE -ne 0) { throw "nightly rustc failed for $pkg $target" }
                    foreach ($line in $out) {
                        $s = "$line"
                        if ($s -match 'time:\s+([0-9.]+);.*\bexpand_crate\b') {
                            $expTimes += ([double]::Parse($Matches[1], [System.Globalization.CultureInfo]::InvariantCulture) * 1000.0)
                        } elseif ($s -match 'time:\s+([0-9.]+);.*\btype_check_crate\b') {
                            $tcTimes += ([double]::Parse($Matches[1], [System.Globalization.CultureInfo]::InvariantCulture) * 1000.0)
                        } elseif ($s -match 'time:\s+([0-9.]+);.*\btotal\b') {
                            $totTimes += ([double]::Parse($Matches[1], [System.Globalization.CultureInfo]::InvariantCulture) * 1000.0)
                        }
                    }
                }
                if ($expTimes.Count -gt 0) { $expandMs = (Get-Stats -Values $expTimes).Median }
                if ($tcTimes.Count -gt 0) { $typecheckMs = (Get-Stats -Values $tcTimes).Median }
                if ($totTimes.Count -gt 0) { $rustcTotalMs = (Get-Stats -Values $totTimes).Median }
            }

            $compileRows.Add([PSCustomObject]@{
                Version      = $v.Label
                Target       = $target
                CheckMs      = $checkStats.Median
                ReleaseMs    = $releaseStats.Median
                ExpandMs     = $expandMs
                TypecheckMs  = $typecheckMs
                RustcTotalMs = $rustcTotalMs
            })
        }
    }
}

# Generate Markdown report & console summary
$md = New-Object System.Collections.Generic.List[string]
$md.Add('# sscanf Version Comparison Benchmark')
$md.Add('')
$md.Add("Generated: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')")
$md.Add("Rustc: $(& rustc --version)")
$md.Add('')
$md.Add('All numeric benchmarks override regexes to `[0-9]+` (and `[0-9]+(?:\.[0-9]+)?` for floats) so `0.4.4`, `0.5.0`, and `1.0.0` compile and match identical regexes.')
$md.Add('')

if ($runtimeRows.Count -gt 0) {
    $md.Add('## Runtime Performance (Median)')
    $md.Add('')
    $md.Add('- **Compile + Parse (1x)**: Cold first call in-process (`Instant::now()`), excluding OS process startup.')
    $md.Add("- **Compile + ${multiIters}x Parse**: Cold start + $multiIters parses in a loop.")
    $md.Add('- **Parse only (1x)**: Steady-state single parse latency (after static cache / `Parser` creation).')
    $md.Add("- **Parse only (${multiIters}x)**: Steady-state $multiIters parses in a loop.")
    $md.Add('')
    $md.Add("| Case | Version | API | Compile + Parse (1x) | Compile + ${multiIters}x Parse | Parse only (1x) | Parse only (${multiIters}x) |")
    $md.Add('| ---- | ------- | --- | -------------------: | ------------------------: | --------------: | --------------------: |')

    foreach ($r in $runtimeRows) {
        $md.Add("| $($r.Case) | $($r.Version) | ``$($r.Api)`` | $(Format-DurationNs $r.ColdSingleNs) | $(Format-DurationNs $r.ColdMultiNs) | $(Format-DurationNs $r.WarmSingleNs) | $(Format-DurationNs $r.WarmMultiNs) |")
    }
    $md.Add('')

    # Relative comparison vs 0.4.4 (sscanf!)
    $md.Add('### Relative Comparison vs `0.4.4` (`sscanf!`)')
    $md.Add('')
    $md.Add('| Case | Version | API | Compile + Parse (1x) | Compile + 1000x Parse | Parse only (1x) |')
    $md.Add('| ---- | ------- | --- | -------------------: | --------------------: | --------------: |')
    foreach ($case in $cases) {
        $base = $runtimeRows | Where-Object { $_.Case -eq $case -and $_.Version -eq '0.4.4' -and $_.Api -eq 'sscanf!' } | Select-Object -First 1
        foreach ($r in ($runtimeRows | Where-Object { $_.Case -eq $case -and $_.Version -ne '0.4.4' })) {
            $c1 = Format-Relative -Base $base.ColdSingleNs -Target $r.ColdSingleNs
            $cm = Format-Relative -Base $base.ColdMultiNs -Target $r.ColdMultiNs
            $w1 = Format-Relative -Base $base.WarmSingleNs -Target $r.WarmSingleNs
            $md.Add("| $case | $($r.Version) | ``$($r.Api)`` | $c1 | $cm | $w1 |")
        }
    }
    $md.Add('')
}

if ($compileRows.Count -gt 0) {
    $md.Add('## Compilation & Proc-Macro Time (Median)')
    $md.Add('')
    $md.Add('Dependencies are pre-built; only the benchmark binary crate is cleaned (`cargo clean -p`) and recompiled.')
    $md.Add('`Delta` columns subtract `compile_baseline` for that version to isolate the overhead added by `sscanf`.')
    $md.Add('')
    $md.Add('| Version | Target | `cargo check` | Delta check | `cargo build --release` | Delta release | `expand_crate` (nightly) | Delta expand | `type_check_crate` (nightly) |')
    $md.Add('| ------- | ------ | ------------: | ----------: | ----------------------: | ------------: | -----------------------: | -----------: | ---------------------------: |')

    foreach ($v in $versions) {
        $base = $compileRows | Where-Object { $_.Version -eq $v.Label -and $_.Target -eq 'compile_baseline' } | Select-Object -First 1
        foreach ($r in ($compileRows | Where-Object { $_.Version -eq $v.Label })) {
            $dCheck = if ($r.Target -eq 'compile_baseline') { '-' } else { ('{0:+0.0;-0.0;0.0} ms' -f ($r.CheckMs - $base.CheckMs)) }
            $dRel   = if ($r.Target -eq 'compile_baseline') { '-' } else { ('{0:+0.0;-0.0;0.0} ms' -f ($r.ReleaseMs - $base.ReleaseMs)) }
            $expStr = if ($null -ne $r.ExpandMs) { ('{0:N1} ms' -f $r.ExpandMs) } else { '-' }
            $dExp   = if ($null -ne $r.ExpandMs -and $r.Target -ne 'compile_baseline') { ('{0:+0.0;-0.0;0.0} ms' -f ($r.ExpandMs - $base.ExpandMs)) } else { '-' }
            $tcStr  = if ($null -ne $r.TypecheckMs) { ('{0:N1} ms' -f $r.TypecheckMs) } else { '-' }

            $md.Add("| $($r.Version) | ``$($r.Target)`` | $('{0:N1} ms' -f $r.CheckMs) | $dCheck | $('{0:N1} ms' -f $r.ReleaseMs) | $dRel | $expStr | $dExp | $tcStr |")
        }
    }
    $md.Add('')
}

$reportPath = Join-Path $resultsDir 'report.md'
[System.IO.File]::WriteAllLines($reportPath, $md, (New-Object System.Text.UTF8Encoding -ArgumentList $false))

if ($runtimeRows.Count -gt 0) {
    $runtimeRows | Export-Csv -Path (Join-Path $resultsDir 'runtime.csv') -NoTypeInformation
}
if ($compileRows.Count -gt 0) {
    $compileRows | Export-Csv -Path (Join-Path $resultsDir 'compile.csv') -NoTypeInformation
}

Write-Host "`n=== Summary written to $reportPath ===" -ForegroundColor Green
$md -join "`n" | Write-Host
