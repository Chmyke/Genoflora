# Single verification command of the project. Every check that must stay true is attached here.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1 [-Quick]
#   (default) full check, at the end of a batch: every test, the long whole-plant runs included
#             (about 28 minutes on the reference machine, measured 2026-12-09), then the targets:
#             tests in a module `target` (#[ignore = "target: ..."]) that say what the plant must
#             do and does not do yet. Each is reported as met or not; none turns the check red.
#   -Quick    short check, to iterate: format, clippy, the judge without its long runs (tests
#             marked #[ignore = "long..."]), one short run of the card against the judge and one
#             picture of the view. It never replaces the full check before a commit of a batch.
# Exit code: 0 when every step is green, 1 otherwise. Keep this file pure ASCII.
param([switch]$Quick)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$results = New-Object System.Collections.ArrayList

function Invoke-Step([string]$name, [scriptblock]$action, [switch]$Target) {
    Write-Host ""
    Write-Host "== $name" -ForegroundColor Cyan
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    $global:LASTEXITCODE = 0
    & $action
    $ok = ($LASTEXITCODE -eq 0)
    $watch.Stop()
    [void]$results.Add([pscustomobject]@{ Name = $name; Ok = $ok; Target = [bool]$Target; Seconds = [math]::Round($watch.Elapsed.TotalSeconds, 1) })
}

Invoke-Step 'format' { cargo fmt --all -- --check }
Invoke-Step 'clippy (workspace, no warning)' { cargo clippy --workspace --all-targets -- -D warnings }
if ($Quick) {
    Invoke-Step 'judge (short tests)' { cargo test -p geno_sim --quiet }
    Invoke-Step 'card against judge (one short run)' { cargo test -p geno_gpu --test against_judge --quiet -- --exact matches_the_judge_cell_by_cell_on_a_short_run }
    Invoke-Step 'view (one picture)' { cargo test -p geno_view --test offscreen --quiet -- --exact a_division_does_not_change_the_silhouette }
} else {
    Invoke-Step 'tests (workspace, long ones included)' { cargo test --workspace --quiet -- --include-ignored --skip target:: }
    # One step per target, so that each is reported on its own.
    $targets = @(cargo test --workspace --quiet -- --list --ignored | ForEach-Object { if ($_ -match '^(\S*target::\S+): test$') { $Matches[1] } })
    foreach ($t in $targets) {
        Invoke-Step "target $t" { cargo test --workspace --quiet -- --ignored --exact $t } -Target
    }
}

Write-Host ""
$failed = @($results | Where-Object { -not $_.Ok -and -not $_.Target })
foreach ($r in $results) {
    $color = 'Green'; $mark = 'OK  '
    if ($r.Target) { $mark = 'MET ' }
    if (-not $r.Ok -and $r.Target) { $color = 'Yellow'; $mark = 'NOT ' }
    elseif (-not $r.Ok) { $color = 'Red'; $mark = 'FAIL' }
    Write-Host ("{0} {1,-60} {2,7}s" -f $mark, $r.Name, $r.Seconds) -ForegroundColor $color
}
$kind = 'FULL'
if ($Quick) { $kind = 'QUICK' }
if ($failed.Count -gt 0) {
    Write-Host "VERDICT ($kind): RED ($($failed.Count) step(s) failed)" -ForegroundColor Red
    exit 1
}
Write-Host "VERDICT ($kind): GREEN" -ForegroundColor Green
exit 0
