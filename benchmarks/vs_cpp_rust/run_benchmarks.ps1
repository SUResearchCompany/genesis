# Reproducible Head-to-Head CPU Benchmark Runner: Genesis v0.2 vs C++17 vs Rust
# Windows PowerShell 5.1 compatible (no && or ||)

$ErrorActionPreference = "Stop"
$env:Path = [System.Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [System.Environment]::GetEnvironmentVariable('Path','User')

$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$BenchDir = $PSScriptRoot
$BuildDir = Join-Path $BenchDir "out"
if (-not (Test-Path $BuildDir)) { New-Item -ItemType Directory -Path $BuildDir | Out-Null }

Write-Host "=== Building Genesis v0.2 compiler (release) ==="
Push-Location $Root
cargo build --release
if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }
Pop-Location
$GenesisExe = Join-Path $Root "target\release\genesis.exe"

$vswhere = "C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe"
$vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$vcvars = Join-Path $vsPath "VC\Auxiliary\Build\vcvars64.bat"

$GenSrc      = Join-Path $BenchDir "bench_genesis.gen"
$CppSrc      = Join-Path $BenchDir "bench_cpp.cpp"
$CppScalSrc  = Join-Path $BenchDir "bench_cpp_scalarized.cpp"
$RsSrc       = Join-Path $BenchDir "bench_rust.rs"

$GenBin         = Join-Path $BuildDir "bench_genesis.exe"
$CppStdBin      = Join-Path $BuildDir "bench_cpp_std.exe"
$CppFastBin     = Join-Path $BuildDir "bench_cpp_fast.exe"
$CppScalStdBin  = Join-Path $BuildDir "bench_cpp_scal_std.exe"
$CppScalFastBin = Join-Path $BuildDir "bench_cpp_scal_fast.exe"
$RsBin          = Join-Path $BuildDir "bench_rust.exe"

Write-Host "=== Compiling Genesis benchmark (--release) ==="
& $GenesisExe build $GenSrc -o $GenBin --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "=== Compiling C++17 benchmarks (Idiomatic & Hand-Scalarized, std FP & /fp:fast) ==="
$bat = Join-Path $BuildDir "build_cpp.bat"
@"
@echo off
call "$vcvars" >nul
if errorlevel 1 exit /b %errorlevel%
cl /nologo /std:c++17 /EHsc /O2 /arch:AVX2 "$CppSrc" /Fo:"$BuildDir\cpp_std.obj" /Fe:"$CppStdBin"
if errorlevel 1 exit /b %errorlevel%
cl /nologo /std:c++17 /EHsc /O2 /arch:AVX2 /fp:fast "$CppSrc" /Fo:"$BuildDir\cpp_fast.obj" /Fe:"$CppFastBin"
if errorlevel 1 exit /b %errorlevel%
cl /nologo /std:c++17 /EHsc /O2 /arch:AVX2 "$CppScalSrc" /Fo:"$BuildDir\cpp_scal_std.obj" /Fe:"$CppScalStdBin"
if errorlevel 1 exit /b %errorlevel%
cl /nologo /std:c++17 /EHsc /O2 /arch:AVX2 /fp:fast "$CppScalSrc" /Fo:"$BuildDir\cpp_scal_fast.obj" /Fe:"$CppScalFastBin"
"@ | Set-Content -Path $bat -Encoding ASCII
& cmd.exe /C $bat
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "=== Compiling Rust benchmark (rustc -C opt-level=3 -C target-cpu=native) ==="
rustc -C opt-level=3 -C target-cpu=native $RsSrc -o $RsBin
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

function Count-LOC($path) {
    return (Get-Content $path | Where-Object { $_.Trim() -ne "" -and -not $_.Trim().StartsWith("#") -and -not $_.Trim().StartsWith("//") }).Count
}

function Run-Trials($label, $exe, $srcPath, $trials) {
    $times = @()
    $checksum = ""
    for ($t = 1; $t -le $trials; $t++) {
        $lines = & $exe
        if ($LASTEXITCODE -ne 0) { throw "Benchmark $label failed on trial $t" }
        $ms = 0.0; $mps = 0.0; $cs = ""
        foreach ($line in $lines) {
            if ($line -match "^ELAPSED_MS=(.+)$") { $ms = [double]$Matches[1] }
            elseif ($line -match "^M_PARTICLES_SEC=(.+)$") { $mps = [double]$Matches[1] }
            elseif ($line -match "^CHECKSUM=(.+)$") { $cs = $Matches[1] }
        }
        $times += $ms
        $checksum = $cs
        Write-Host ("  [{0}] Trial {1}: {2:N2} ms | {3:N2} M/s | checksum={4}" -f $label, $t, $ms, $mps, $cs)
    }
    $sortedMs = $times | Sort-Object
    $medianMs = $sortedMs[1]
    $medianMps = 100.0 / ($medianMs / 1000.0)
    $sizeKB = [math]::Round((Get-Item $exe).Length / 1024.0, 1)
    $loc = Count-LOC $srcPath
    return [PSCustomObject]@{
        Target      = $label
        MedianMs    = [math]::Round($medianMs, 2)
        MedianMps   = [math]::Round($medianMps, 2)
        BinaryKB    = $sizeKB
        LOC         = $loc
        Checksum    = $checksum
    }
}

Write-Host ""
Write-Host "=== Running 3 Trials Each (1,000,000 Bodies x 100 Cayley Rotor Steps) ==="
$results = @()
$results += Run-Trials "Genesis v0.2 (--release)"                 $GenBin         $GenSrc     3
$results += Run-Trials "C++17 Idiomatic (/O2 /arch:AVX2)"         $CppStdBin      $CppSrc     3
$results += Run-Trials "C++17 Idiomatic (/O2 /arch:AVX2 /fp:fast)" $CppFastBin    $CppSrc     3
$results += Run-Trials "C++17 Hand-Scalarized (/O2 /arch:AVX2)"   $CppScalStdBin  $CppScalSrc 3
$results += Run-Trials "C++17 Hand-Scalarized (/O2 /fp:fast)"     $CppScalFastBin $CppScalSrc 3
$results += Run-Trials "Rust (-C opt-level=3 target-cpu=native)"  $RsBin          $RsSrc      3

Write-Host ""
Write-Host "=== SUMMARY TABLE (MEDIAN OF 3 TRIALS) ==="
$results | Format-Table -AutoSize | Out-String | Write-Output
