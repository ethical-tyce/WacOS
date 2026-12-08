# Platform-independent launcher regression tests. No shell process or desktop changes.
$ErrorActionPreference = 'Stop'
$testOut = Join-Path $PSScriptRoot 'target\lumen-tests'
New-Item -ItemType Directory -Force -Path $testOut | Out-Null
foreach ($module in @('lumen', 'lumen_jobs')) {
    $source = Join-Path $PSScriptRoot "shell\src\$module.rs"
    $binary = Join-Path $testOut "$module-tests.exe"
    & rustc --edition=2021 --test $source -o $binary
    if ($LASTEXITCODE) { throw "Failed to compile $module tests" }
    & $binary
    if ($LASTEXITCODE) { throw "$module tests failed" }
}
